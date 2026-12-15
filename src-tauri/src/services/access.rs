use std::path::{Path, PathBuf};

/// Keeps a user-granted folder readable until dropped.
pub struct FolderGrant {
    path: PathBuf,
    #[cfg(target_os = "macos")]
    url: Option<objc2::rc::Retained<objc2_foundation::NSURL>>,
}

impl FolderGrant {
    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::path::PathBuf;

    use objc2::rc::Retained;
    use objc2::runtime::Bool;
    use objc2_foundation::{
        NSData, NSString, NSURL, NSURLBookmarkCreationOptions, NSURLBookmarkResolutionOptions,
    };

    use super::FolderGrant;

    pub fn create_bookmark(path: &std::path::Path) -> Option<Vec<u8>> {
        let text = NSString::from_str(&path.to_string_lossy());
        let url = NSURL::fileURLWithPath_isDirectory(&text, true);
        let data = url
            .bookmarkDataWithOptions_includingResourceValuesForKeys_relativeToURL_error(
                NSURLBookmarkCreationOptions::WithSecurityScope
                    | NSURLBookmarkCreationOptions::SecurityScopeAllowOnlyReadAccess,
                None,
                None,
            )
            .ok()?;
        Some(data.to_vec())
    }

    pub fn open_bookmark(bytes: &[u8]) -> Option<FolderGrant> {
        let data = NSData::with_bytes(bytes);
        let mut stale = Bool::new(false);
        let url = unsafe {
            NSURL::URLByResolvingBookmarkData_options_relativeToURL_bookmarkDataIsStale_error(
                &data,
                NSURLBookmarkResolutionOptions::WithSecurityScope,
                None,
                std::ptr::addr_of_mut!(stale),
            )
            .ok()?
        };
        if !unsafe { url.startAccessingSecurityScopedResource() } {
            return None;
        }
        let Some(path) = url.path().map(|value| PathBuf::from(value.to_string())) else {
            unsafe { url.stopAccessingSecurityScopedResource() };
            return None;
        };
        Some(FolderGrant {
            path,
            url: Some(url),
        })
    }

    pub fn release(url: &Retained<NSURL>) {
        unsafe { url.stopAccessingSecurityScopedResource() }
    }
}

#[cfg(target_os = "macos")]
impl Drop for FolderGrant {
    fn drop(&mut self) {
        if let Some(url) = &self.url {
            macos::release(url);
        }
    }
}

#[cfg(target_os = "macos")]
pub use macos::{create_bookmark as remember, open_bookmark as open_saved};

#[cfg(not(target_os = "macos"))]
pub fn remember(_path: &Path) -> Option<Vec<u8>> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn open_saved(_bytes: &[u8]) -> Option<FolderGrant> {
    None
}

pub fn plain(path: PathBuf) -> FolderGrant {
    FolderGrant {
        path,
        #[cfg(target_os = "macos")]
        url: None,
    }
}
