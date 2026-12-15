#![allow(deprecated, unexpected_cfgs)]
use std::process::Command;

use cocoa::appkit::{NSApplicationActivationOptions, NSRunningApplication};
use cocoa::base::{BOOL, NO, id, nil};
use cocoa::foundation::{NSAutoreleasePool, NSString};
use core_foundation::base::TCFType;
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::CFDictionary;
use core_foundation::string::CFString;
use core_foundation_sys::array::{CFArrayGetCount, CFArrayGetValueAtIndex, CFArrayRef};
use core_foundation_sys::base::{CFRelease, CFRetain, CFTypeRef};
use core_foundation_sys::dictionary::CFDictionaryRef;
use core_foundation_sys::string::CFStringRef;
use objc::{class, msg_send, sel};

use crate::models::account::Account;
use crate::models::chrome_channel::ChromeChannel;
use crate::services::launch_error::{LaunchError, SwitchOutcome};
use crate::services::matching::{NamedAccount, match_open_account_ids};

const MAX_AX_SEARCH_DEPTH: usize = 12;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> BOOL;
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> BOOL;
    fn AXUIElementCreateApplication(pid: i32) -> CFTypeRef;
    fn AXUIElementCopyAttributeValue(
        element: CFTypeRef,
        attribute: CFStringRef,
        value: *mut CFTypeRef,
    ) -> i32;
    fn AXUIElementPerformAction(element: CFTypeRef, action: CFStringRef) -> i32;
}

struct Ax(CFTypeRef);

impl Ax {
    fn app(pid: i32) -> Option<Self> {
        let element = unsafe { AXUIElementCreateApplication(pid) };
        if element.is_null() {
            None
        } else {
            Some(Self(element))
        }
    }

    fn copy(&self, attribute: &str) -> Option<Self> {
        let name = CFString::new(attribute);
        let mut value: CFTypeRef = std::ptr::null();
        let status = unsafe {
            AXUIElementCopyAttributeValue(self.0, name.as_concrete_TypeRef(), &mut value)
        };
        if status == 0 && !value.is_null() {
            Some(Self(value))
        } else {
            None
        }
    }

    fn string(&self, attribute: &str) -> Option<String> {
        let value = self.copy(attribute)?;
        let text = unsafe { CFString::wrap_under_create_rule(value.0 as CFStringRef) };
        std::mem::forget(value);
        Some(text.to_string())
    }

    fn elements(&self) -> Vec<Self> {
        unsafe {
            let array = self.0 as CFArrayRef;
            let count = CFArrayGetCount(array);
            let mut elements = Vec::with_capacity(count as usize);
            for index in 0..count {
                let child = CFArrayGetValueAtIndex(array, index);
                if !child.is_null() {
                    elements.push(Self(CFRetain(child)));
                }
            }
            elements
        }
    }

    fn children(&self) -> Vec<Self> {
        self.copy("AXChildren")
            .map(|array| array.elements())
            .unwrap_or_default()
    }

    fn press(&self) -> bool {
        let action = CFString::new("AXPress");
        unsafe { AXUIElementPerformAction(self.0, action.as_concrete_TypeRef()) == 0 }
    }
}

impl Drop for Ax {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CFRelease(self.0) }
        }
    }
}

fn with_running_app<T>(bundle_id: &str, action: impl FnOnce(i32, id) -> T) -> Option<T> {
    unsafe {
        let pool = NSAutoreleasePool::new(nil);
        let bundle = NSString::alloc(nil).init_str(bundle_id);
        let apps: id = msg_send![class!(NSRunningApplication), runningApplicationsWithBundleIdentifier: bundle];
        let count: usize = msg_send![apps, count];
        let result = if count == 0 {
            None
        } else {
            let app: id = msg_send![apps, objectAtIndex: 0usize];
            let pid: i32 = msg_send![app, processIdentifier];
            Some(action(pid, app))
        };
        let _: id = msg_send![bundle, release];
        pool.drain();
        result
    }
}

pub fn has_accessibility_permission() -> bool {
    unsafe { AXIsProcessTrusted() != NO }
}

pub fn open_accessibility_settings() {
    let pairs = [(
        CFString::new("AXTrustedCheckOptionPrompt"),
        CFBoolean::true_value(),
    )];
    let options = CFDictionary::from_CFType_pairs(&pairs);
    unsafe { AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef()) };
    let _ = Command::new("open")
        .args([
            "-b",
            "com.apple.systempreferences",
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility",
        ])
        .spawn();
}

pub fn open_file_settings() {
    let _ = Command::new("open")
        .args([
            "-b",
            "com.apple.systempreferences",
            "x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders",
        ])
        .spawn();
}

pub fn switch_profile(account: &Account) -> SwitchOutcome {
    let Some(outcome) = with_running_app(account.channel.bundle_id(), |pid, app| {
        if !has_accessibility_permission() {
            return SwitchOutcome::Failed(LaunchError::AccessibilityDisabled);
        }
        let Some(application) = Ax::app(pid) else {
            return SwitchOutcome::Failed(LaunchError::ActionFailed);
        };
        let Some(menu_bar) = application.copy("AXMenuBar") else {
            return SwitchOutcome::Failed(LaunchError::ActionFailed);
        };
        let mut matches = Vec::new();
        find_profile_menu_items(
            &menu_bar,
            account.menu_title.as_str(),
            MAX_AX_SEARCH_DEPTH,
            &mut matches,
        );
        if matches.len() != 1 {
            return SwitchOutcome::Failed(LaunchError::ProfileNotInMenu);
        }
        if !matches[0].press() {
            return SwitchOutcome::Failed(LaunchError::ActionFailed);
        }
        unsafe {
            let _: BOOL = app.activateWithOptions_(
                NSApplicationActivationOptions::NSApplicationActivateIgnoringOtherApps,
            );
        }
        SwitchOutcome::Switched
    }) else {
        return SwitchOutcome::NotOpen;
    };
    outcome
}

pub fn open_account_ids(channel: ChromeChannel, accounts: &[Account]) -> Option<Vec<String>> {
    if with_running_app(channel.bundle_id(), |_, _| ()).is_none() {
        return Some(Vec::new());
    }
    if !has_accessibility_permission() {
        return None;
    }
    let Some(Some(titles)) = with_running_app(channel.bundle_id(), |pid, _| {
        let application = Ax::app(pid)?;
        let windows = application.copy("AXWindows")?;
        Some(
            windows
                .elements()
                .into_iter()
                .filter_map(|window| window.string("AXTitle"))
                .collect::<Vec<_>>(),
        )
    }) else {
        return None;
    };
    let named = accounts
        .iter()
        .map(|account| NamedAccount {
            id: account.id.as_str(),
            window_profile_name: account.window_profile_name.as_str(),
        })
        .collect::<Vec<_>>();
    Some(match_open_account_ids(&titles, &named))
}

fn find_profile_menu_items(
    element: &Ax,
    title: &str,
    remaining_depth: usize,
    matches: &mut Vec<Ax>,
) {
    if remaining_depth == 0 {
        return;
    }
    for child in element.children() {
        let identifier = child.string("AXIdentifier");
        let child_title = child.string("AXTitle");
        if identifier.as_deref() == Some("switchToProfileFromMenu:")
            && child_title.as_deref() == Some(title)
        {
            matches.push(child);
            continue;
        }
        find_profile_menu_items(&child, title, remaining_depth - 1, matches);
    }
}
