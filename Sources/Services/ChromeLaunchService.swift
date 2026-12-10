import Foundation
import AppKit
import ApplicationServices

enum ChromeLaunchError: LocalizedError {
    case executableNotFound(channel: ChromeChannel)
    case permissionDenied
    case processStartFailed(underlying: Error)
    case profileNotFound
    case chromeNotRunning
    case switchProfileFailed(reason: SwitchFailureReason)

    enum SwitchFailureReason {
        case accessibilityDisabled
        case profileNotInMenu
        case actionFailed
    }

    var errorDescription: String? {
        switch self {
        case .executableNotFound(let channel):
            return String(localized: "Could not find \(channel.name). Make sure it is installed in Applications.")
        case .permissionDenied:
            return String(localized: "Permission denied. Please grant file access in System Settings.")
        case .processStartFailed(let error):
            return String(localized: "Failed to start Chrome: \(error.localizedDescription)")
        case .profileNotFound:
            return String(localized: "Profile not found. The account may have been deleted.")
        case .chromeNotRunning:
            return String(localized: "Chrome is not running.")
        case .switchProfileFailed(let reason):
            switch reason {
            case .accessibilityDisabled:
                return String(localized: "Accessibility permission is required to switch Chrome windows.")
            case .profileNotInMenu:
                return String(localized: "Could not identify this account in the Chrome Profiles menu. Check the profile name and try again.")
            case .actionFailed:
                return String(localized: "Chrome could not switch profiles. Close any open Chrome menus or dialogs and try again.")
            }
        }
    }
}

struct ChromeLaunchService {
    static func launch(_ account: Account, url: String? = nil) throws {
        // Check if executable exists
        let executable = account.channel.executable
        guard FileManager.default.fileExists(atPath: executable.path) else {
            AppLogger.error(ChromeLaunchError.executableNotFound(channel: account.channel),
                             context: "Launch check", category: .launch)
            throw ChromeLaunchError.executableNotFound(channel: account.channel)
        }

        // If Chrome is running and no URL specified, switch profile
        if url == nil,
           let chrome = NSRunningApplication.runningApplications(
            withBundleIdentifier: account.channel.bundleIdentifier
           ).first {
            try switchProfile(account, in: chrome)
            return
        }

        // Start new Chrome process
        try startChromeProcess(account, url: url)
    }

    private static func startChromeProcess(_ account: Account, url: String?) throws {
        let task = Process()
        task.executableURL = account.channel.executable
        task.arguments = ["--profile-directory=\(account.profileDirectory)"]
        task.arguments?.append(contentsOf: url.map { [$0] } ?? ["--new-window", "chrome://newtab/"])

        AppLogger.info("Starting Chrome: \(account.channel.name) with profile \(account.profileDirectory)",
                       category: .launch)

        do {
            try task.run()
            AppLogger.info("Chrome launched successfully", category: .launch)
        } catch {
            AppLogger.error(error, context: "Process start", category: .launch)
            throw ChromeLaunchError.processStartFailed(underlying: error)
        }
    }

    private static func switchProfile(_ account: Account, in chrome: NSRunningApplication) throws {
        guard AccessibilityHelper.hasPermission() else {
            AppLogger.info("Accessibility permission not granted", category: .accessibility)
            throw ChromeLaunchError.switchProfileFailed(reason: .accessibilityDisabled)
        }

        let app = AXUIElementCreateApplication(chrome.processIdentifier)
        guard let menuBar = AccessibilityHelper.attribute(app, kAXMenuBarAttribute, as: AXUIElement.self) else {
            throw ChromeLaunchError.switchProfileFailed(reason: .actionFailed)
        }

        let menuItems = AccessibilityHelper.children(of: menuBar)
        let entries = menuItems
            .flatMap(AccessibilityHelper.children)
            .flatMap(AccessibilityHelper.children)
            .filter { entry in
                AccessibilityHelper.attribute(entry, kAXIdentifierAttribute, as: String.self) == "switchToProfileFromMenu:" &&
                AccessibilityHelper.attribute(entry, kAXTitleAttribute, as: String.self) == account.menuTitle
            }

        // Validate unique match
        guard entries.count == 1, let entry = entries.first else {
            AppLogger.info("Profile menu entry not found or ambiguous for: \(account.menuTitle)",
                           category: .accessibility)
            throw ChromeLaunchError.switchProfileFailed(reason: .profileNotInMenu)
        }

        guard AccessibilityHelper.performAction(entry, kAXPressAction as String) else {
            AppLogger.info("Failed to perform press action on menu entry", category: .accessibility)
            throw ChromeLaunchError.switchProfileFailed(reason: .actionFailed)
        }

        NSApp.yieldActivation(to: chrome)
        chrome.activate()

        AppLogger.info("Successfully switched to profile: \(account.menuTitle)", category: .accessibility)
    }

    static func detectOpenWindows(for channel: ChromeChannel, accounts: [Account]) -> Set<String>? {
        guard let chrome = NSRunningApplication.runningApplications(
            withBundleIdentifier: channel.bundleIdentifier
        ).first else {
            return []
        }

        guard AccessibilityHelper.hasPermission() else {
            return nil
        }

        let application = AXUIElementCreateApplication(chrome.processIdentifier)
        guard let windows = AccessibilityHelper.attribute(
            application,
            kAXWindowsAttribute,
            as: [AXUIElement].self
        ) else {
            return nil
        }

        let titles = windows.compactMap {
            AccessibilityHelper.attribute($0, kAXTitleAttribute, as: String.self)
        }

        let names = Dictionary(grouping: accounts, by: \.windowProfileName)
        let sortedNames = names.keys.sorted { $0.count > $1.count }

        // Chrome adds the profile name as the final component of its accessible window title
        return Set(titles.compactMap { title in
            guard let name = sortedNames.first(where: { title.hasSuffix(" - \($0)") }),
                  let profiles = names[name], profiles.count == 1 else {
                return nil
            }
            return profiles[0].id
        })
    }
}
