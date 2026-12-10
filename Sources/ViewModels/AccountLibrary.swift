import Foundation
import SwiftUI

@MainActor
@Observable
final class AccountLibrary {
    private(set) var accounts: [Account] = AccountScanService.cachedAccounts()
    private(set) var readyChannels: Set<ChromeChannel> = []
    private(set) var failedChannels: Set<ChromeChannel> = []
    private(set) var blockedChannels: Set<ChromeChannel> = []
    private(set) var hasScanned = false
    private(set) var isRefreshing = false
    private(set) var openAccountIDs: [ChromeChannel: Set<String>] = [:]

    private var selectedFolder: URL?
    private var needsRescan = false
    private var usageStats = UsageStatistics.load()

    var sortPreference: SortPreference = .email {
        didSet { sortAccounts() }
    }

    init() {
        // Restore security-scoped bookmark on launch
        if let bookmarkData = UserDefaults.standard.data(forKey: "ChromeFolderBookmark") {
            restoreBookmark(bookmarkData)
            // Restore will set selectedFolder, trigger initial refresh
            refresh()
        }
    }

    func refresh(selectedFolder: URL? = nil) {
        if let selectedFolder {
            self.selectedFolder = selectedFolder
            saveBookmark(for: selectedFolder)
        }

        guard !isRefreshing else {
            if selectedFolder != nil {
                needsRescan = true
            }
            return
        }

        isRefreshing = true
        let previous = accounts
        let folder = self.selectedFolder

        Task {
            let scan = await Task.detached(priority: .userInitiated) {
                AccountScanService.scan(previous: previous, selectedFolder: folder)
            }.value

            accounts = scan.accounts
            readyChannels = scan.readyChannels
            failedChannels = scan.failedChannels
            blockedChannels = scan.blockedChannels
            hasScanned = true
            isRefreshing = false

            sortAccounts()
            refreshWindowStatus()

            if needsRescan {
                needsRescan = false
                refresh()
            }
        }
    }

    func refreshWindowStatus() {
        let grouped = Dictionary(grouping: accounts, by: \.channel)
        openAccountIDs = [:]

        for (channel, profiles) in grouped where readyChannels.contains(channel) {
            openAccountIDs[channel] = ChromeLaunchService.detectOpenWindows(
                for: channel,
                accounts: profiles
            )
        }
    }

    func recordLaunch(accountID: String) {
        usageStats.recordLaunch(accountID: accountID)
    }

    func launchCount(for accountID: String) -> Int {
        usageStats.launchCount(for: accountID)
    }

    func lastLaunchDate(for accountID: String) -> Date? {
        usageStats.lastLaunchDate(for: accountID)
    }

    private func sortAccounts() {
        switch sortPreference {
        case .email:
            sortByEmail()
        case .frequency:
            sortByFrequency()
        case .recent:
            sortByRecent()
        }
    }

    private func sortByEmail() {
        accounts.sort { first, second in
            let firstEmail = first.profile.user_name ?? ""
            let secondEmail = second.profile.user_name ?? ""

            // Accounts with emails come first
            if firstEmail.isEmpty != secondEmail.isEmpty {
                return !firstEmail.isEmpty
            }

            let order = firstEmail.caseInsensitiveCompare(secondEmail)
            if order != .orderedSame {
                return order == .orderedAscending
            }

            return first.id < second.id
        }
    }

    private func sortByFrequency() {
        accounts.sort { first, second in
            let firstCount = usageStats.launchCount(for: first.id)
            let secondCount = usageStats.launchCount(for: second.id)

            if firstCount != secondCount {
                return firstCount > secondCount
            }

            // Fall back to email sort
            return (first.profile.user_name ?? "") < (second.profile.user_name ?? "")
        }
    }

    private func sortByRecent() {
        accounts.sort { first, second in
            let firstName = usageStats.lastLaunchDate(for: first.id)
            let secondName = usageStats.lastLaunchDate(for: second.id)

            if let firstDate = firstName, let secondDate = secondName {
                return firstDate > secondDate
            } else if firstName != nil {
                return true
            } else if secondName != nil {
                return false
            }

            // Fall back to email sort
            return (first.profile.user_name ?? "") < (second.profile.user_name ?? "")
        }
    }

    // MARK: - Security-Scoped Bookmarks

    private func saveBookmark(for url: URL) {
        do {
            let bookmarkData = try url.bookmarkData(
                options: .withSecurityScope,
                includingResourceValuesForKeys: nil,
                relativeTo: nil
            )
            UserDefaults.standard.set(bookmarkData, forKey: "ChromeFolderBookmark")
            AppLogger.info("Saved security-scoped bookmark for: \(url.path)", category: .permissions)
        } catch {
            AppLogger.error(error, context: "Saving bookmark", category: .permissions)
        }
    }

    private func restoreBookmark(_ bookmarkData: Data) {
        var isStale = false
        do {
            let url = try URL(
                resolvingBookmarkData: bookmarkData,
                options: .withSecurityScope,
                relativeTo: nil,
                bookmarkDataIsStale: &isStale
            )

            if isStale {
                AppLogger.info("Bookmark is stale, will re-save on next selection", category: .permissions)
            } else {
                selectedFolder = url
                AppLogger.info("Restored security-scoped bookmark: \(url.path)", category: .permissions)
            }
        } catch {
            AppLogger.error(error, context: "Restoring bookmark", category: .permissions)
        }
    }
}
