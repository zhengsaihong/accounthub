import Foundation

struct SearchService {
    /// Performs fuzzy search on accounts
    static func search(query: String, in accounts: [Account]) -> [Account] {
        let trimmed = query.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return accounts }

        let results = accounts.filter { account in
            matchesQuery(trimmed, in: account.searchText)
        }

        // Prioritize exact email matches
        let exact = results.filter { matchesEmail(trimmed, in: $0) }
        let others = results.filter { !matchesEmail(trimmed, in: $0) }

        return exact + others
    }

    private static func matchesEmail(_ query: String, in account: Account) -> Bool {
        guard let email = account.profile.user_name else { return false }
        return email.caseInsensitiveCompare(query) == .orderedSame
    }

    private static func matchesQuery(_ query: String, in text: String) -> Bool {
        // Standard contains search
        if text.localizedStandardContains(query) {
            return true
        }

        // Fuzzy search: check if all characters in query appear in order
        return fuzzyMatch(query: query.lowercased(), in: text.lowercased())
    }

    private static func fuzzyMatch(query: String, in text: String) -> Bool {
        var queryIndex = query.startIndex
        let queryEnd = query.endIndex

        for char in text {
            if queryIndex < queryEnd && char == query[queryIndex] {
                queryIndex = query.index(after: queryIndex)
            }
            if queryIndex == queryEnd {
                return true
            }
        }

        return queryIndex == queryEnd
    }
}
