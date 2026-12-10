import Foundation

struct UsageStatistics: Codable {
    private(set) var launchCounts: [String: Int] = [:]
    private(set) var lastLaunched: [String: Date] = [:]

    private static var cacheURL: URL {
        URL.cachesDirectory.appendingPathComponent("local.chrome-account-launcher/UsageStats.json")
    }

    static func load() -> UsageStatistics {
        guard let data = try? Data(contentsOf: cacheURL),
              let stats = try? JSONDecoder().decode(UsageStatistics.self, from: data) else {
            return UsageStatistics()
        }
        return stats
    }

    mutating func recordLaunch(accountID: String) {
        launchCounts[accountID, default: 0] += 1
        lastLaunched[accountID] = Date()
        save()
    }

    func launchCount(for accountID: String) -> Int {
        launchCounts[accountID, default: 0]
    }

    func lastLaunchDate(for accountID: String) -> Date? {
        lastLaunched[accountID]
    }

    func frequentlyUsedAccounts(limit: Int = 10) -> [String] {
        Array(launchCounts.sorted { $0.value > $1.value }
            .prefix(limit)
            .map(\.key))
    }

    private func save() {
        let folder = Self.cacheURL.deletingLastPathComponent()
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true,
                                                 attributes: [.posixPermissions: 0o700])
        if let data = try? JSONEncoder().encode(self) {
            try? data.write(to: Self.cacheURL, options: .atomic)
        }
    }
}

enum SortPreference: String, Codable, CaseIterable {
    case email
    case frequency
    case recent

    var label: String {
        switch self {
        case .email: return "邮箱"
        case .frequency: return "最常用"
        case .recent: return "最近使用"
        }
    }
}
