import Foundation
import SwiftUI

struct ChromeState: Decodable {
    struct ProfileIndex: Decodable {
        let info_cache: [String: Profile]
    }

    struct Profile: Codable, Sendable {
        let name: String
        let user_name: String?
        let gaia_name: String?
        let gaia_given_name: String?
        let gaia_picture_file_name: String?
        let is_using_default_name: Bool?
        let enterprise_label: String?

        var localName: String {
            enterprise_label.flatMap { $0.isEmpty ? nil : $0 } ?? name
        }

        var menuGivenName: String {
            gaia_given_name.flatMap { $0.isEmpty ? nil : $0 } ?? gaia_name ?? ""
        }

        var hasCustomName: Bool {
            is_using_default_name != true || localName != name
        }

        func menuTitle(otherProfiles: [Self]) -> String {
            let givenName = menuGivenName
            guard !givenName.isEmpty else { return localName }
            guard givenName.caseInsensitiveCompare(localName) != .orderedSame else { return givenName }

            // Chrome adds the local name when the given name alone is ambiguous
            let needsDisambiguation = otherProfiles.contains {
                $0.menuGivenName == givenName &&
                (!$0.hasCustomName || givenName.caseInsensitiveCompare($0.localName) == .orderedSame)
            }
            return hasCustomName || needsDisambiguation ? "\(givenName) (\(localName))" : givenName
        }
    }

    let profile: ProfileIndex
}

struct Account: Identifiable, Codable, Sendable {
    let channel: ChromeChannel
    let profileDirectory: String
    let profile: ChromeState.Profile
    let avatarData: Data?
    let menuTitle: String

    var id: String { "\(channel.rawValue):\(profileDirectory)" }

    var displayName: String {
        profile.gaia_name.flatMap { $0.isEmpty ? nil : $0 } ?? profile.name
    }

    var searchText: String {
        [profile.name, profile.user_name ?? "", profile.gaia_name ?? "", profile.gaia_given_name ?? ""]
            .joined(separator: " ")
    }

    var windowProfileName: String {
        if profile.is_using_default_name == true,
           profile.menuGivenName.isEmpty,
           let email = profile.user_name, !email.isEmpty {
            return email
        }
        return menuTitle
    }
}

struct AccountCheck: Codable {
    enum Result: String, Codable, CaseIterable {
        case usable, signInRequired, verificationRequired

        var label: LocalizedStringKey {
            switch self {
            case .usable: return "Usable"
            case .signInRequired: return "Sign-in required"
            case .verificationRequired: return "Verification required"
            }
        }
    }

    let result: Result
    let date: Date
}

enum ChromeChannel: String, CaseIterable, Codable, Sendable {
    case stable, beta, dev, canary

    var bundleIdentifier: String {
        self == .stable ? "com.google.Chrome" : "com.google.Chrome.\(rawValue)"
    }

    var name: String {
        self == .stable ? "Chrome" : "Chrome \(rawValue.capitalized)"
    }

    static var dataRoot: URL {
        FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent("Library/Application Support/Google", isDirectory: true)
    }

    var directory: URL {
        Self.dataRoot.appendingPathComponent(name, isDirectory: true)
    }

    var executable: URL {
        let appName = "Google \(name)"
        return URL(fileURLWithPath: "/Applications/\(appName).app/Contents/MacOS/\(appName)")
    }
}
