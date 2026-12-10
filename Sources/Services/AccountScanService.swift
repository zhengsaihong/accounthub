import Foundation

struct AccountScanResult: Sendable {
    var accounts: [Account] = []
    var readyChannels: Set<ChromeChannel> = []
    var failedChannels: Set<ChromeChannel> = []
    var blockedChannels: Set<ChromeChannel> = []
}

enum AccountScanService {
    private static var cacheURL: URL {
        URL.cachesDirectory.appendingPathComponent("local.chrome-account-launcher/Accounts.json")
    }

    static func cachedAccounts() -> [Account] {
        guard let data = try? Data(contentsOf: cacheURL) else {
            AppLogger.info("No cached accounts found", category: .accounts)
            return []
        }
        guard let accounts = try? JSONDecoder().decode([Account].self, from: data) else {
            AppLogger.info("Failed to decode cached accounts", category: .accounts)
            return []
        }
        AppLogger.info("Loaded \(accounts.count) cached accounts", category: .accounts)
        return accounts
    }

    static func scan(previous: [Account], selectedFolder: URL? = nil) -> AccountScanResult {
        let accessed = selectedFolder?.startAccessingSecurityScopedResource() == true
        defer { if accessed { selectedFolder?.stopAccessingSecurityScopedResource() } }

        var result = AccountScanResult()

        for channel in ChromeChannel.allCases {
            do {
                let directory = resolveDirectory(for: channel, selectedFolder: selectedFolder)
                let channelAccounts = try scanChannel(channel, in: directory)
                result.accounts.append(contentsOf: channelAccounts)
                result.readyChannels.insert(channel)
                AppLogger.info("Scanned \(channel.name): \(channelAccounts.count) accounts", category: .accounts)
            } catch let error as CocoaError where error.code == .fileReadNoSuchFile {
                AppLogger.debug("\(channel.name) directory not found", category: .accounts)
                continue
            } catch {
                AppLogger.error(error, context: "Scanning \(channel.name)", category: .accounts)
                result.failedChannels.insert(channel)
                if (error as? CocoaError)?.code == .fileReadNoPermission {
                    result.blockedChannels.insert(channel)
                    AppLogger.info("\(channel.name) access blocked", category: .permissions)
                }
                result.accounts.append(contentsOf: previous.filter { $0.channel == channel })
            }
        }

        if !result.readyChannels.isEmpty || result.failedChannels.isEmpty {
            saveCache(result.accounts)
        }

        return result
    }

    private static func resolveDirectory(for channel: ChromeChannel, selectedFolder: URL?) -> URL {
        guard let selectedFolder else { return channel.directory }

        let standardized = selectedFolder.standardizedFileURL
        if standardized == ChromeChannel.dataRoot.standardizedFileURL {
            return selectedFolder.appendingPathComponent(channel.name, isDirectory: true)
        } else if standardized == channel.directory.standardizedFileURL {
            return selectedFolder
        } else {
            return channel.directory
        }
    }

    private static func scanChannel(_ channel: ChromeChannel, in folder: URL) throws -> [Account] {
        let data = try Data(contentsOf: folder.appendingPathComponent("Local State"))
        let profiles = try JSONDecoder().decode(ChromeState.self, from: data).profile.info_cache

        return profiles.compactMap { directory, profile in
            guard isValidProfileDirectory(directory) else { return nil }

            let avatarData = loadAvatar(
                for: profile,
                in: folder.appendingPathComponent(directory, isDirectory: true)
            )
            let otherProfiles = profiles.filter { $0.key != directory }.map(\.value)
            return Account(
                channel: channel,
                profileDirectory: directory,
                profile: profile,
                avatarData: avatarData,
                menuTitle: profile.menuTitle(otherProfiles: otherProfiles)
            )
        }
    }

    /// "Default" or "Profile N" where N is an integer
    private static func isValidProfileDirectory(_ name: String) -> Bool {
        if name == "Default" { return true }
        guard name.hasPrefix("Profile ") else { return false }
        let suffix = name.dropFirst("Profile ".count)
        return !suffix.isEmpty && suffix.allSatisfy(\.isNumber)
    }

    private static func loadAvatar(for profile: ChromeState.Profile, in profileFolder: URL) -> Data? {
        guard profile.gaia_picture_file_name == "Google Profile Picture.png" else { return nil }
        return try? Data(contentsOf: profileFolder.appendingPathComponent("Google Profile Picture.png"))
    }

    private static func saveCache(_ accounts: [Account]) {
        let folder = cacheURL.deletingLastPathComponent()
        try? FileManager.default.createDirectory(
            at: folder,
            withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
        guard let data = try? JSONEncoder().encode(accounts) else {
            AppLogger.info("Failed to encode accounts for caching", category: .accounts)
            return
        }
        do {
            try data.write(to: cacheURL, options: .atomic)
        } catch {
            AppLogger.error(error, context: "Saving account cache", category: .accounts)
        }
    }
}
