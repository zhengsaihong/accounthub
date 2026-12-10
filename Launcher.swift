import SwiftUI
import AppKit
import ApplicationServices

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
            // Chrome adds the local name when the given name alone is ambiguous.
            let needsDisambiguation = otherProfiles.contains {
                $0.menuGivenName == givenName &&
                (!$0.hasCustomName || givenName.caseInsensitiveCompare($0.localName) == .orderedSame)
            }
            return hasCustomName || needsDisambiguation ? "\(givenName) (\(localName))" : givenName
        }
    }
    let profile: ProfileIndex
}

private struct Account: Identifiable, Codable, Sendable {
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
        [profile.name, profile.user_name ?? "", profile.gaia_name ?? "", profile.gaia_given_name ?? ""].joined(separator: " ")
    }

    var windowProfileName: String {
        if profile.is_using_default_name == true, profile.menuGivenName.isEmpty,
           let email = profile.user_name, !email.isEmpty {
            return email
        }
        return menuTitle
    }
}

private struct AccountCheck: Codable {
    enum Result: String, Codable, CaseIterable {
        case usable, signInRequired, verificationRequired

        var label: LocalizedStringKey {
            switch self {
            case .usable: "Usable"
            case .signInRequired: "Sign-in required"
            case .verificationRequired: "Verification required"
            }
        }
    }

    let result: Result
    let date: Date
}

@main
enum LauncherMain {
    @MainActor
    static func main() {
        let primaryLanguage = Locale.preferredLanguages.first ?? "en"
        let language = Locale.Language(identifier: primaryLanguage)
        let appLanguage = language.languageCode?.identifier == "zh" ? primaryLanguage : "en"

        // Set the process language before SwiftUI and the native menus load their resources.
        let defaults = UserDefaults.standard
        var arguments = defaults.volatileDomain(forName: UserDefaults.argumentDomain)
        arguments["AppleLanguages"] = [appLanguage]
        defaults.setVolatileDomain(arguments, forName: UserDefaults.argumentDomain)

        Launcher.main()
    }
}

struct Launcher: App {
    @State private var library = AccountLibrary()

    private static let menuBarIcon: NSImage? = {
        let bundle = Bundle.main
        // The workspace icon lookup can return stale artwork after an in-place update.
        guard let iconName = bundle.object(forInfoDictionaryKey: "CFBundleIconFile") as? String,
              let iconURL = bundle.url(forResource: iconName, withExtension: "icns"),
              let icon = NSImage(contentsOf: iconURL) else { return nil }
        return NSImage(size: NSSize(width: 20, height: 20), flipped: false) { bounds in
            icon.draw(in: bounds)
            return true
        }
    }()

    var body: some Scene {
        WindowGroup("Chrome Account Launcher", id: "accounts") {
            AccountList(library: library)
        }
        .defaultSize(width: 780, height: 620)
        .commands { AboutCommand() }

        MenuBarExtra {
            AccountList(library: library, compact: true)
        } label: {
            if let icon = Self.menuBarIcon {
                Image(nsImage: icon)
                    .renderingMode(.original)
                    .accessibilityLabel("Chrome Account Launcher")
            }
        }
        .menuBarExtraStyle(.window)

        Window("About Chrome Account Launcher", id: "about") {
            VStack(spacing: 0) {
                Image(nsImage: NSApp.applicationIconImage)
                    .resizable()
                    .frame(width: 86, height: 86)
                    .accessibilityHidden(true)
                Text("Chrome Account Launcher")
                    .font(.title2.bold())
                    .padding(.top, 10)
                Text("Version \(Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "")")
                    .padding(.top, 8)
                Text("Quickly switch between Chrome accounts")
                    .foregroundStyle(.secondary)
                    .padding(.top, 12)
                Link(destination: URL(string: "https://github.com/zhengsaihong")!) {
                    Text(verbatim: "https://github.com/zhengsaihong")
                        .underline()
                }
                .padding(.top, 16)
                Text(verbatim: "Copyright © 2026 zhengsaihong.\nAll rights reserved.")
                    .font(.footnote)
                    .padding(.top, 24)
            }
            .multilineTextAlignment(.center)
            .frame(width: 360, height: 286)
        }
        .defaultLaunchBehavior(.suppressed)
        .restorationBehavior(.disabled)
        .windowResizability(.contentSize)
        .defaultPosition(.center)
    }
}

private struct AboutCommand: Commands {
    @Environment(\.openWindow) private var openWindow

    var body: some Commands {
        CommandGroup(replacing: .appInfo) {
            Button("About Chrome Account Launcher") { openWindow(id: "about") }
        }
    }
}

private enum ChromeChannel: String, CaseIterable, Codable, Sendable {
    case stable, beta, dev, canary

    var bundleIdentifier: String { self == .stable ? "com.google.Chrome" : "com.google.Chrome.\(rawValue)" }

    var name: String { self == .stable ? "Chrome" : "Chrome \(rawValue.capitalized)" }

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

@MainActor
@Observable
private final class AccountLibrary {
    private(set) var accounts = AccountScan.cachedAccounts()
    private(set) var readyChannels: Set<ChromeChannel> = []
    private(set) var failedChannels: Set<ChromeChannel> = []
    private(set) var blockedChannels: Set<ChromeChannel> = []
    private(set) var hasScanned = false
    private(set) var isRefreshing = false
    private var selectedFolder: URL?
    private var needsRescan = false

    func refresh(selectedFolder: URL? = nil) {
        if let selectedFolder { self.selectedFolder = selectedFolder }
        guard !isRefreshing else {
            if selectedFolder != nil { needsRescan = true }
            return
        }
        isRefreshing = true
        let previous = accounts
        let folder = self.selectedFolder
        Task {
            let scan = await Task.detached(priority: .userInitiated) {
                AccountScan.read(previous: previous, selectedFolder: folder)
            }.value
            accounts = scan.accounts
            readyChannels = scan.readyChannels
            failedChannels = scan.failedChannels
            blockedChannels = scan.blockedChannels
            hasScanned = true
            isRefreshing = false
            if needsRescan {
                needsRescan = false
                refresh()
            }
        }
    }
}

private struct AccountScan: Sendable {
    var accounts: [Account] = []
    var readyChannels: Set<ChromeChannel> = []
    var failedChannels: Set<ChromeChannel> = []
    var blockedChannels: Set<ChromeChannel> = []

    private static var cacheURL: URL {
        URL.cachesDirectory.appendingPathComponent("local.chrome-account-launcher/Accounts.json")
    }

    static func cachedAccounts() -> [Account] {
        guard let data = try? Data(contentsOf: cacheURL) else { return [] }
        return (try? JSONDecoder().decode([Account].self, from: data)) ?? []
    }

    static func read(previous: [Account], selectedFolder: URL? = nil) -> Self {
        let accessed = selectedFolder?.startAccessingSecurityScopedResource() == true
        defer {
            if accessed { selectedFolder?.stopAccessingSecurityScopedResource() }
        }
        var result = Self()
        for channel in ChromeChannel.allCases {
            do {
                let directory = if let selectedFolder, selectedFolder.standardizedFileURL == ChromeChannel.dataRoot.standardizedFileURL {
                    selectedFolder.appendingPathComponent(channel.name, isDirectory: true)
                } else if let selectedFolder, selectedFolder.standardizedFileURL == channel.directory.standardizedFileURL {
                    selectedFolder
                } else {
                    channel.directory
                }
                result.accounts.append(contentsOf: try readChannel(channel, in: directory))
                result.readyChannels.insert(channel)
            } catch let error as CocoaError where error.code == .fileReadNoSuchFile {
                continue
            } catch {
                result.failedChannels.insert(channel)
                if (error as? CocoaError)?.code == .fileReadNoPermission {
                    result.blockedChannels.insert(channel)
                }
                result.accounts.append(contentsOf: previous.filter { $0.channel == channel })
            }
        }
        result.accounts.sort { first, second in
            let firstEmail = first.profile.user_name ?? ""
            let secondEmail = second.profile.user_name ?? ""
            if firstEmail.isEmpty != secondEmail.isEmpty { return !firstEmail.isEmpty }
            let order = firstEmail.caseInsensitiveCompare(secondEmail)
            if order != .orderedSame { return order == .orderedAscending }
            return first.id < second.id
        }
        if !result.readyChannels.isEmpty || result.failedChannels.isEmpty {
            let folder = cacheURL.deletingLastPathComponent()
            try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true,
                                                     attributes: [.posixPermissions: 0o700])
            if let data = try? JSONEncoder().encode(result.accounts) {
                try? data.write(to: cacheURL, options: .atomic)
            }
        }
        return result
    }

    private static func readChannel(_ channel: ChromeChannel, in folder: URL) throws -> [Account] {
        let data = try Data(contentsOf: folder.appendingPathComponent("Local State"))
        let profiles = try JSONDecoder().decode(ChromeState.self, from: data).profile.info_cache
        return profiles.compactMap { directory, profile in
            guard directory == "Default" || directory.wholeMatch(of: /Profile [0-9]+/) != nil else { return nil }
            let avatarData: Data? = if profile.gaia_picture_file_name == "Google Profile Picture.png" {
                try? Data(contentsOf: folder.appendingPathComponent(directory, isDirectory: true)
                    .appendingPathComponent("Google Profile Picture.png"))
            } else {
                nil
            }
            let otherProfiles = profiles.filter { $0.key != directory }.map(\.value)
            return Account(channel: channel, profileDirectory: directory, profile: profile, avatarData: avatarData,
                           menuTitle: profile.menuTitle(otherProfiles: otherProfiles))
        }
    }
}

private struct AccountList: View {
    let library: AccountLibrary
    var compact = false
    @Environment(\.openWindow) private var openWindow
    @AppStorage("didCompletePermissionSetup") private var didCompletePermissionSetup = false
    @AppStorage("accountChecks") private var accountCheckData = Data()
    @State private var query = ""
    @State private var status = ""
    @State private var hasAccessibilityPermission = AXIsProcessTrusted()
    @State private var showsAccessibilityPrompt = false
    @State private var showsPermissionCheck = false
    @State private var openAccountIDs: [ChromeChannel: Set<String>] = [:]
    @State private var detailID: String?
    @FocusState private var searchFocused: Bool

    private var accounts: [Account] { library.accounts }

    private var hasMultipleChannels: Bool { Set(accounts.map(\.channel)).count > 1 }

    private var search: String { query.trimmingCharacters(in: .whitespacesAndNewlines) }

    private var matches: [Account] {
        guard !search.isEmpty else { return accounts }
        let results = accounts.filter { $0.searchText.localizedStandardContains(search) }
        let exact = results.filter(matchesEmail)
        return exact + results.filter { !matchesEmail($0) }
    }

    private func matchesEmail(_ account: Account) -> Bool {
        account.profile.user_name?.caseInsensitiveCompare(search) == .orderedSame
    }

    private let accent = Color(red: 0.08, green: 0.49, blue: 0.43)

    var body: some View {
        Group {
            if compact {
                content.frame(width: 374, height: 418)
            } else {
                content.frame(minWidth: 420, idealWidth: 780, minHeight: 400, idealHeight: 620)
            }
        }
        .background(Color(nsColor: .windowBackgroundColor))
        .task {
            refresh()
            searchFocused = true
            if !compact && !didCompletePermissionSetup {
                showsPermissionCheck = true
            }
        }
        .onReceive(NotificationCenter.default.publisher(for: NSApplication.didBecomeActiveNotification)) { _ in
            refresh()
        }
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.didBecomeKeyNotification)) { _ in
            if compact { refresh() }
        }
        .onChange(of: library.isRefreshing) { _, refreshing in
            if !refreshing { refreshWindowStatus() }
        }
        .alert("Allow Accessibility Access", isPresented: $showsAccessibilityPrompt) {
            Button("Open System Settings", action: openAccessibilitySettings)
            Button("Later", role: .cancel) {}
        } message: {
            Text("accessibility.permission.explanation")
        }
        .sheet(isPresented: $showsPermissionCheck, onDismiss: {
            searchFocused = true
        }) {
            permissionCheck
                .interactiveDismissDisabled()
        }
    }

    private var content: some View {
        VStack(alignment: .leading, spacing: 16) {
            HStack(spacing: 12) {
                Text("Google Accounts").font(.system(size: compact ? 17 : 28, weight: .semibold))
                Spacer()
                if compact {
                    Button("Open Main Window") {
                        openWindow(id: "accounts")
                        NSApp.activate()
                    }
                } else {
                    Button {
                        showsPermissionCheck = true
                        refresh()
                    } label: {
                        Label("Permissions", systemImage: "lock.shield")
                    }
                }
            }

            if let account = accounts.first(where: { $0.id == detailID }) {
                accountDetails(account)
            } else {
                searchBar
                accountResults
            }
        }
        .padding(.horizontal, compact ? 14 : 22)
        .padding(.top, compact ? 14 : 20)
        .padding(.bottom, compact ? 14 : 16)
    }

    private var searchBar: some View {
        HStack(spacing: 10) {
            Image(systemName: "magnifyingglass").foregroundStyle(.secondary)
            TextField("Search by email or name", text: $query)
                .textFieldStyle(.plain)
                .font(.system(size: 15))
                .focused($searchFocused)
                .onSubmit {
                    let results = matches
                    let exact = results.filter(matchesEmail)
                    guard !search.isEmpty else { return }
                    let candidates = exact.isEmpty ? results : exact
                    if candidates.count == 1, let account = candidates.first { launch(account) }
                }
            if !query.isEmpty {
                Button {
                    query = ""
                    searchFocused = true
                } label: {
                    Image(systemName: "xmark.circle.fill").foregroundStyle(.secondary)
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Clear Search")
            }
        }
        .padding(.horizontal, 14)
        .frame(height: compact ? 36 : 44)
        .background(Color(nsColor: .controlBackgroundColor), in: RoundedRectangle(cornerRadius: 12))
        .overlay {
            RoundedRectangle(cornerRadius: 12)
                .strokeBorder(searchFocused ? accent.opacity(0.65) : Color.primary.opacity(0.12))
                .allowsHitTesting(false)
        }
    }

    private var permissionCheck: some View {
        VStack(alignment: .leading, spacing: 18) {
            Text("Permission Check").font(.title2.bold())

            VStack(alignment: .leading, spacing: 7) {
                Label("Chrome File Access", systemImage: "folder").font(.headline)
                Text("Reads local Chrome profiles and avatars to show your accounts.")
                    .foregroundStyle(.secondary)
                if !library.hasScanned {
                    ProgressView("Finding Chrome accounts…")
                } else if library.readyChannels.isEmpty && library.failedChannels.isEmpty {
                    Text("No Chrome data files found. Open Chrome once, then check again.")
                        .foregroundStyle(.secondary)
                } else if library.failedChannels.isEmpty {
                    Label("Readable", systemImage: "checkmark.circle.fill").foregroundStyle(.green)
                } else {
                    let summary: LocalizedStringKey = if library.blockedChannels.isEmpty {
                        library.readyChannels.isEmpty ? "Read failed" : "Some Chrome data could not be read"
                    } else {
                        library.readyChannels.isEmpty ? "Access blocked" : "Some Chrome data access is blocked"
                    }
                    Label(summary, systemImage: "exclamationmark.circle").foregroundStyle(.orange)
                    Text("If automatic reading fails, choose the Chrome folder. The launcher will find the account data.")
                        .foregroundStyle(.secondary)
                    HStack {
                        if !library.blockedChannels.isEmpty {
                            Button("Files and Folders Settings", action: openFileSettings)
                        }
                        Button("Choose Chrome Folder", action: chooseFolder)
                            .disabled(library.isRefreshing)
                    }
                }
            }

            Divider()

            VStack(alignment: .leading, spacing: 7) {
                Label("Accessibility", systemImage: "accessibility").font(.headline)
                Text("Switches to the correct Chrome window when Chrome is running.")
                    .foregroundStyle(.secondary)
                if hasAccessibilityPermission {
                    Label("Enabled", systemImage: "checkmark.circle.fill").foregroundStyle(.green)
                } else {
                    HStack {
                        Label("Permission needed", systemImage: "exclamationmark.circle").foregroundStyle(.orange)
                        Spacer()
                        Button("Accessibility Settings", action: openAccessibilitySettings)
                    }
                }
            }

            HStack {
                Button("Check Again", action: refresh)
                    .disabled(library.isRefreshing)
                if library.isRefreshing && library.hasScanned {
                    ProgressView().controlSize(.small)
                }
                Spacer()
                Button("Continue") {
                    didCompletePermissionSetup = true
                    showsPermissionCheck = false
                }
                .buttonStyle(.borderedProminent)
                .keyboardShortcut(.defaultAction)
                .disabled(!library.hasScanned)
            }
        }
        .padding(24)
        .frame(width: 490)
    }

    private var accountResults: some View {
        Group {
            if !status.isEmpty {
                Label(status, systemImage: "info.circle").font(.callout).foregroundStyle(.secondary)
            }

            if !hasAccessibilityPermission {
                HStack {
                    Label("Accessibility access is needed to switch Chrome windows.", systemImage: "accessibility")
                    Spacer()
                    if compact {
                        Button("Open System Settings", action: openAccessibilitySettings)
                    } else {
                        Button("Permission Check") { showsPermissionCheck = true }
                    }
                }
                .font(.callout)
            }

            if !library.failedChannels.isEmpty {
                VStack(alignment: .leading, spacing: 6) {
                    Label(library.readyChannels.isEmpty ? "Could not refresh Chrome accounts." : "Could not refresh some Chrome accounts.",
                          systemImage: "exclamationmark.triangle")
                    if accounts.contains(where: { library.failedChannels.contains($0.channel) }) {
                        Text("Cached accounts from those browsers are unavailable until refresh succeeds.")
                            .foregroundStyle(.secondary)
                    }
                    HStack {
                        Button("Retry", action: refresh)
                        if !compact {
                            Button("Permission Check") { showsPermissionCheck = true }
                        }
                    }
                    .disabled(library.isRefreshing)
                }
                .font(.callout)
            }

            VStack(alignment: .leading, spacing: 8) {
                ViewThatFits(in: .horizontal) {
                    HStack {
                        accountCount
                        Spacer(minLength: 8)
                        accountDetailsHint
                    }
                    VStack(alignment: .leading, spacing: 3) {
                        accountCount
                        accountDetailsHint
                    }
                }
                if accounts.isEmpty && library.isRefreshing {
                    ProgressView("Finding Chrome accounts…")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else if matches.isEmpty {
                    VStack(spacing: 8) {
                        Image(systemName: accounts.isEmpty ? "person.crop.rectangle" : "magnifyingglass")
                            .font(.title2)
                        Text(accounts.isEmpty ? String(localized: "No accounts") : String(localized: "No matching accounts"))
                    }
                    .foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else if compact {
                    ScrollView {
                        LazyVStack(spacing: 4) {
                            ForEach(matches) { account in accountButton(account) { compactRow(account) } }
                        }
                        .padding(2)
                    }
                } else {
                    ScrollView {
                        LazyVGrid(columns: [GridItem(.adaptive(minimum: 218), spacing: 12)], spacing: 12) {
                            ForEach(matches) { account in
                                accountButton(account) { accountCard(account) }
                            }
                        }
                        .padding(2)
                    }
                }
            }
            .frame(maxHeight: .infinity)
        }
    }

    private var accountCount: some View {
        Text(search.isEmpty
             ? String(localized: "All Accounts · \(accounts.count)")
             : String(localized: "Search Results · \(matches.count)"))
            .font(.subheadline.weight(.semibold))
            .foregroundStyle(.secondary)
    }

    @ViewBuilder
    private var accountDetailsHint: some View {
        if !matches.isEmpty {
            Text("Right-click an account for details")
                .font(.caption)
                .foregroundStyle(.secondary)
        }
    }

    private func accountButton<Label: View>(_ account: Account, @ViewBuilder label: () -> Label) -> some View {
        Button {
            launch(account)
        } label: {
            label()
        }
        .buttonStyle(AccountCardStyle())
        .disabled(!library.readyChannels.contains(account.channel))
        .contextMenu {
            Button("Account Details") { detailID = account.id }
        }
    }

    private func compactRow(_ account: Account) -> some View {
        HStack(spacing: 9) {
            avatar(account, size: 30)
            VStack(alignment: .leading, spacing: 2) {
                Text(account.displayName).font(.callout.weight(.semibold))
                if let email = account.profile.user_name, email != account.displayName {
                    Text(email).font(.caption).foregroundStyle(.secondary)
                }
                if hasMultipleChannels {
                    Text(account.channel.name).font(.caption2).foregroundStyle(.secondary)
                }
            }
            .lineLimit(1)
            Spacer(minLength: 4)
            openWindowDot(account)
            openAccountLabel
        }
        .padding(7)
        .contentShape(Rectangle())
    }

    private var openAccountLabel: some View {
        Label("Open", systemImage: "arrow.up.right")
            .font(.caption.weight(.semibold))
            .foregroundStyle(accent)
            .padding(.horizontal, 8)
            .padding(.vertical, 5)
            .background(accent.opacity(0.10), in: Capsule())
            .fixedSize()
    }

    private func accountDetails(_ account: Account) -> some View {
        let checkKey = "\(account.profileDirectory):\(account.profile.user_name ?? "")"
        let canOpen = library.readyChannels.contains(account.channel)
        let check = (try? JSONDecoder().decode([String: AccountCheck].self, from: accountCheckData))?[checkKey]
        return VStack(alignment: .leading, spacing: 12) {
            Button {
                detailID = nil
                searchFocused = true
            } label: {
                Label("Back to Accounts", systemImage: "chevron.left")
            }

            HStack(spacing: 10) {
                avatar(account, size: 42)
                VStack(alignment: .leading, spacing: 3) {
                    Text(account.displayName).font(.headline)
                    if let email = account.profile.user_name, !email.isEmpty {
                        Text(email).foregroundStyle(.secondary).textSelection(.enabled)
                    }
                }
            }

            LabeledContent("Chrome Profile", value: account.profile.localName)
            LabeledContent("Browser", value: account.channel.name)
            LabeledContent("Window Status") { windowIndicator(account) }
            Divider()
            LabeledContent("Recorded Google Status") {
                Text(check?.result.label ?? "Not checked yet")
            }
            if let check {
                LabeledContent("Last Checked") {
                    Text(check.date, format: .dateTime.year().month().day().hour().minute())
                }
            }
            if library.failedChannels.contains(account.channel) {
                Text("Refresh failed. Showing the previous list. Retry to open accounts.")
                    .font(.caption).foregroundStyle(.secondary)
                Button("Retry", action: refresh)
            } else if !status.isEmpty {
                Text(status).font(.caption).foregroundStyle(.secondary)
            }
            Button("Open Google Account Page") {
                launch(account, url: "https://myaccount.google.com/")
            }
            .disabled(!canOpen)

            Menu("Record Check Result") {
                ForEach(AccountCheck.Result.allCases, id: \.self) { result in
                    Button(result.label) {
                        var checks = (try? JSONDecoder().decode([String: AccountCheck].self, from: accountCheckData)) ?? [:]
                        checks[checkKey] = AccountCheck(result: result, date: .now)
                        if let updated = try? JSONEncoder().encode(checks) { accountCheckData = updated }
                    }
                }
            }
            .disabled(!canOpen)
            Spacer(minLength: 0)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }

    private func windowIndicator(_ account: Account) -> some View {
        let windows = openAccountIDs[account.channel]
        let isAvailable = windows != nil && library.readyChannels.contains(account.channel)
        let isOpen = isAvailable && windows?.contains(account.id) == true
        let label: LocalizedStringKey = if !isAvailable {
            "Window status unavailable"
        } else if isOpen {
            "Window open"
        } else {
            "No window detected"
        }
        return Label(label, systemImage: isOpen ? "circle.fill" : "circle")
            .font(.caption2)
            .foregroundStyle(isOpen ? .green : .secondary)
            .fixedSize()
    }

    @ViewBuilder
    private func openWindowDot(_ account: Account) -> some View {
        if library.readyChannels.contains(account.channel), openAccountIDs[account.channel]?.contains(account.id) == true {
            Circle()
                .fill(.green)
                .frame(width: 7, height: 7)
                .help("Window open")
                .accessibilityLabel("Window open")
        }
    }

    private func avatar(_ account: Account, size: CGFloat) -> some View {
        Group {
            if let data = account.avatarData, let image = NSImage(data: data) {
                Image(nsImage: image).resizable().scaledToFill()
            } else {
                Image(systemName: "person.crop.circle.fill").resizable().foregroundStyle(.secondary)
            }
        }
        .frame(width: size, height: size)
        .clipShape(Circle())
        .overlay { Circle().strokeBorder(Color.primary.opacity(0.08)) }
        .accessibilityHidden(true)
    }

    private func openAccessibilitySettings() {
        let options = [kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String: true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(options)
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility") {
            NSWorkspace.shared.open(url)
        }
    }

    private func openFileSettings() {
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders") {
            NSWorkspace.shared.open(url)
        }
    }

    private func accountCard(_ account: Account) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(alignment: .top) {
                avatar(account, size: 42)

                Spacer()
                openWindowDot(account)
                openAccountLabel
            }

            VStack(alignment: .leading, spacing: 4) {
                Text(account.displayName)
                    .font(.system(size: 15, weight: .semibold))
                if let email = account.profile.user_name,
                   email.caseInsensitiveCompare(account.displayName) != .orderedSame {
                    Text(email)
                        .font(.system(size: 12))
                        .foregroundStyle(.secondary)
                }
                if hasMultipleChannels {
                    Text(account.channel.name).font(.caption2).foregroundStyle(.secondary)
                }
            }
            .lineLimit(1)
        }
        .padding(14)
        .frame(maxWidth: .infinity, minHeight: 116, alignment: .topLeading)
        .contentShape(Rectangle())
        .help(account.profile.user_name ?? account.displayName)
    }

    private func chooseFolder() {
        let panel = NSOpenPanel()
        panel.directoryURL = ChromeChannel.dataRoot
        panel.canChooseFiles = false
        panel.canChooseDirectories = true
        panel.prompt = String(localized: "Select Folder")
        panel.message = String(localized: "Select the Chrome folder or its parent Google folder.")
        let delegate = ChromeFolderPicker()
        panel.delegate = delegate
        let response = withExtendedLifetime(delegate) { panel.runModal() }
        guard response == .OK, let url = panel.url else { return }
        library.refresh(selectedFolder: url)
    }

    private func refresh() {
        hasAccessibilityPermission = AXIsProcessTrusted()
        status = ""
        library.refresh()
    }

    private func refreshWindowStatus() {
        let grouped = Dictionary(grouping: accounts, by: \.channel)
        openAccountIDs = [:]
        for (channel, profiles) in grouped where library.readyChannels.contains(channel) {
            openAccountIDs[channel] = openWindows(for: channel, accounts: profiles)
        }
    }

    private func openWindows(for channel: ChromeChannel, accounts: [Account]) -> Set<String>? {
        guard let chrome = NSRunningApplication.runningApplications(withBundleIdentifier: channel.bundleIdentifier).first else {
            return []
        }
        let application = AXUIElementCreateApplication(chrome.processIdentifier)
        guard hasAccessibilityPermission,
              let windows = axAttribute(application, kAXWindowsAttribute, as: [AXUIElement].self) else {
            return nil
        }
        let titles = windows.compactMap { axAttribute($0, kAXTitleAttribute, as: String.self) }
        let names = Dictionary(grouping: accounts, by: \.windowProfileName)
        let sortedNames = names.keys.sorted { $0.count > $1.count }
        // Chrome adds the profile name as the final component of its accessible window title.
        return Set(titles.compactMap { title in
            guard let name = sortedNames.first(where: { title.hasSuffix(" - \($0)") }),
                  let profiles = names[name], profiles.count == 1 else { return nil }
            return profiles[0].id
        })
    }

    private func launch(_ account: Account, url: String? = nil) {
        guard library.readyChannels.contains(account.channel) else { return }
        if url == nil, let chrome = NSRunningApplication.runningApplications(withBundleIdentifier: account.channel.bundleIdentifier).first {
            switchProfile(account, in: chrome)
            return
        }

        let task = Process()
        task.executableURL = account.channel.executable
        task.arguments = ["--profile-directory=\(account.profileDirectory)"]
        task.arguments?.append(contentsOf: url.map { [$0] } ?? ["--new-window", "chrome://newtab/"])
        do {
            try task.run()
            status = ""
        } catch {
            status = String(localized: "Could not start Chrome. Make sure the corresponding Chrome app is installed in Applications.")
        }
    }

    private func switchProfile(_ account: Account, in chrome: NSRunningApplication) {
        hasAccessibilityPermission = AXIsProcessTrusted()
        guard hasAccessibilityPermission else {
            if compact {
                showsAccessibilityPrompt = true
            } else {
                showsPermissionCheck = true
            }
            return
        }

        let app = AXUIElementCreateApplication(chrome.processIdentifier)
        let menuItems = axAttribute(app, kAXMenuBarAttribute, as: AXUIElement.self)
            .map(axChildren) ?? []
        let entries = menuItems.flatMap(axChildren).flatMap(axChildren).filter { entry in
            axAttribute(entry, kAXIdentifierAttribute, as: String.self) == "switchToProfileFromMenu:" &&
                axAttribute(entry, kAXTitleAttribute, as: String.self) == account.menuTitle
        }
        guard accounts.filter({ $0.channel == account.channel && $0.menuTitle == account.menuTitle }).count == 1,
              entries.count == 1, let entry = entries.first else {
            status = String(localized: "Could not identify this account in the Chrome Profiles menu. Check the profile name and try again.")
            return
        }

        guard AXUIElementPerformAction(entry, kAXPressAction as CFString) == .success else {
            status = String(localized: "Chrome could not switch profiles. Close any open Chrome menus or dialogs and try again.")
            return
        }
        NSApp.yieldActivation(to: chrome)
        chrome.activate()
        status = ""
    }

    private func axChildren(_ element: AXUIElement) -> [AXUIElement] {
        axAttribute(element, kAXChildrenAttribute, as: [AXUIElement].self) ?? []
    }

    private func axAttribute<T>(_ element: AXUIElement, _ attribute: String, as type: T.Type) -> T? {
        var result: CFTypeRef?
        guard AXUIElementCopyAttributeValue(element, attribute as CFString, &result) == .success else { return nil }
        return result as? T
    }
}

private final class ChromeFolderPicker: NSObject, NSOpenSavePanelDelegate {
    func panel(_ sender: Any, validate url: URL) throws {
        let folder = url.standardizedFileURL
        guard folder == ChromeChannel.dataRoot.standardizedFileURL ||
              ChromeChannel.allCases.contains(where: { $0.directory.standardizedFileURL == folder }) else {
            throw CocoaError(.fileReadUnknown, userInfo: [
                NSLocalizedDescriptionKey: String(localized: "Select a Chrome data folder under ~/Library/Application Support/Google/.")
            ])
        }
    }
}

private struct AccountCardStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        Card(label: configuration.label, pressed: configuration.isPressed)
    }

    private struct Card<Label: View>: View {
        let label: Label
        let pressed: Bool
        @State private var hovered = false

        var body: some View {
            let shape = RoundedRectangle(cornerRadius: 14)
            label
                .background(Color(nsColor: .controlBackgroundColor), in: shape)
                .background(.background, in: shape)
                .overlay {
                    shape.strokeBorder(Color.primary.opacity(hovered ? 0.24 : 0.10))
                        .allowsHitTesting(false)
                }
                .overlay {
                    shape.fill(Color.primary.opacity(pressed ? 0.09 : hovered ? 0.035 : 0))
                        .allowsHitTesting(false)
                }
                .onHover { hovered = $0 }
        }
    }
}
