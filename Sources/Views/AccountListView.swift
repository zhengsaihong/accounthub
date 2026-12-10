import SwiftUI
import AppKit

struct AccountListView: View {
    let library: AccountLibrary
    var compact = false

    @Environment(\.openWindow) private var openWindow
    @AppStorage("didCompletePermissionSetup") private var didCompletePermissionSetup = false
    @State private var query = ""
    @State private var status = ""
    @State private var hasAccessibilityPermission = AccessibilityHelper.hasPermission()
    @State private var showsAccessibilityPrompt = false
    @State private var showsPermissionCheck = false
    @State private var detailID: String?
    @FocusState private var searchFocused: Bool

    private var accounts: [Account] { library.accounts }

    private var hasMultipleChannels: Bool {
        Set(accounts.map(\.channel)).count > 1
    }

    private var matches: [Account] {
        SearchService.search(query: query, in: accounts)
    }

    var body: some View {
        Group {
            if compact {
                content.frame(width: DesignSystem.Window.compactWidth, height: DesignSystem.Window.compactHeight)
            } else {
                content.frame(
                    minWidth: DesignSystem.Window.minWidth,
                    idealWidth: DesignSystem.Window.idealWidth,
                    minHeight: DesignSystem.Window.minHeight,
                    idealHeight: DesignSystem.Window.idealHeight
                )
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
            // Don't refresh while permission check is open — user is in system settings
            if !showsPermissionCheck {
                refresh()
            }
        }
        .onReceive(NotificationCenter.default.publisher(for: NSWindow.didBecomeKeyNotification)) { _ in
            if compact && !showsPermissionCheck {
                refresh()
            }
        }
        .onChange(of: library.isRefreshing) { _, refreshing in
            if !refreshing { refreshWindowAndStatus() }
        }
        .alert("Allow Accessibility Access", isPresented: $showsAccessibilityPrompt) {
            Button("Open System Settings", action: AccessibilityHelper.openAccessibilitySettings)
            Button("Later", role: .cancel) {}
        } message: {
            Text("accessibility.permission.explanation")
        }
        .sheet(isPresented: $showsPermissionCheck, onDismiss: {
            searchFocused = true
        }) {
            PermissionCheckView(
                isPresented: $showsPermissionCheck,
                didComplete: $didCompletePermissionSetup,
                library: library,
                hasAccessibilityPermission: $hasAccessibilityPermission,
                onRefresh: refresh,
                onChooseFolder: chooseFolder
            )
            .interactiveDismissDisabled()
        }
    }

    // MARK: - Content Layout

    private var content: some View {
        VStack(alignment: .leading, spacing: DesignSystem.Spacing.lg) {
            headerRow

            if let account = accounts.first(where: { $0.id == detailID }) {
                AccountDetailView(
                    account: account,
                    library: library,
                    status: status,
                    onBack: {
                        detailID = nil
                        searchFocused = true
                    },
                    onRetry: refresh,
                    onLaunch: launch
                )
            } else {
                SearchBarView(query: $query, isFocused: $searchFocused, isCompact: compact, onSubmit: submitSearch)
                accountResultsView
            }
        }
        .padding(.horizontal, compact ? 14 : 22)
        .padding(.top, compact ? 14 : 20)
        .padding(.bottom, compact ? 14 : 16)
    }

    private var headerRow: some View {
        HStack(spacing: DesignSystem.Spacing.md) {
            Text("Google Accounts")
                .font(.system(size: compact ? 17 : 28, weight: .semibold))
            Spacer()

            if compact {
                Button("Open Main Window") {
                    openWindow(id: "accounts")
                    NSApp.activate()
                }
            } else {
                headerButtons
            }
        }
    }

    private var allPermissionsGranted: Bool {
        library.hasScanned && library.failedChannels.isEmpty && hasAccessibilityPermission
    }

    private var headerButtons: some View {
        HStack(spacing: DesignSystem.Spacing.sm) {
            // Sort preference menu
            Menu {
                Picker("Sort by", selection: Binding(
                    get: { library.sortPreference },
                    set: { library.sortPreference = $0 }
                )) {
                    ForEach(SortPreference.allCases, id: \.self) { pref in
                        Text(pref.label).tag(pref)
                    }
                }
            } label: {
                Label("Sort", systemImage: "arrow.up.arrow.down")
            }

            if !allPermissionsGranted {
                Button {
                    showsPermissionCheck = true
                    refresh()
                } label: {
                    Label("Permissions", systemImage: "lock.shield")
                }
            }
        }
    }

    // MARK: - Account Results

    private var accountResultsView: some View {
        Group {
            statusMessages

            VStack(alignment: .leading, spacing: DesignSystem.Spacing.sm) {
                accountListHeader

                if accounts.isEmpty && library.isRefreshing {
                    loadingView
                } else if matches.isEmpty {
                    emptyStateView
                } else if compact {
                    compactAccountList
                } else {
                    gridAccountList
                }
            }
            .frame(maxHeight: .infinity)
        }
    }

    @ViewBuilder
    private var statusMessages: some View {
        if !status.isEmpty {
            Label(status, systemImage: "info.circle")
                .font(.callout)
                .foregroundStyle(.secondary)
        }

        if !hasAccessibilityPermission {
            accessibilityWarning
        }

        if !library.failedChannels.isEmpty {
            refreshFailedView
        }
    }

    private var accessibilityWarning: some View {
        HStack {
            Label(
                "Accessibility access is needed to switch Chrome windows.",
                systemImage: "accessibility"
            )
            Spacer()
            if compact {
                Button("Open System Settings", action: AccessibilityHelper.openAccessibilitySettings)
            } else {
                Button("Permission Check") { showsPermissionCheck = true }
            }
        }
        .font(.callout)
    }

    private var refreshFailedView: some View {
        VStack(alignment: .leading, spacing: 6) {
            Label(
                library.readyChannels.isEmpty
                    ? "Could not refresh Chrome accounts."
                    : "Could not refresh some Chrome accounts.",
                systemImage: "exclamationmark.triangle"
            )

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

    private var accountListHeader: some View {
        ViewThatFits(in: .horizontal) {
            HStack {
                accountCountLabel
                Spacer(minLength: DesignSystem.Spacing.sm)
                detailsHint
            }
            VStack(alignment: .leading, spacing: 3) {
                accountCountLabel
                detailsHint
            }
        }
    }

    private var accountCountLabel: some View {
        let searchQuery = query.trimmingCharacters(in: .whitespacesAndNewlines)
        return Text(searchQuery.isEmpty
            ? String(localized: "All Accounts · \(accounts.count)")
            : String(localized: "Search Results · \(matches.count)"))
            .font(.subheadline.weight(.semibold))
            .foregroundStyle(.secondary)
    }

    @ViewBuilder
    private var detailsHint: some View {
        if !matches.isEmpty {
            Text("Right-click an account for details")
                .font(.caption)
                .foregroundStyle(.secondary)
        }
    }

    private var loadingView: some View {
        ProgressView("Finding Chrome accounts…")
            .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private var emptyStateView: some View {
        VStack(spacing: DesignSystem.Spacing.sm) {
            Image(systemName: accounts.isEmpty ? "person.crop.rectangle" : "magnifyingglass")
                .font(.title2)
            Text(accounts.isEmpty
                ? String(localized: "No accounts")
                : String(localized: "No matching accounts"))
        }
        .foregroundStyle(.secondary)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private var compactAccountList: some View {
        ScrollView {
            LazyVStack(spacing: 4) {
                ForEach(matches) { account in
                    accountButton(account) { compactRow(account) }
                }
            }
            .padding(2)
        }
    }

    private var gridAccountList: some View {
        ScrollView {
            LazyVGrid(
                columns: [GridItem(.adaptive(minimum: DesignSystem.Size.cardMinWidth), spacing: DesignSystem.Spacing.md)],
                spacing: DesignSystem.Spacing.md
            ) {
                ForEach(matches) { account in
                    accountButton(account) { accountCard(account) }
                }
            }
            .padding(2)
        }
    }

    // MARK: - Account Cells

    private func accountButton<Label: View>(_ account: Account, @ViewBuilder label: () -> Label) -> some View {
        let button = Button { launch(for: account) } label: { label() }
            .buttonStyle(AccountCardStyle())
            .disabled(!library.readyChannels.contains(account.channel))
            .contextMenu {
                Button("Account Details") { detailID = account.id }
            }

        if let key = shortcutKey(for: account) {
            return AnyView(button.keyboardShortcut(key, modifiers: .command))
        } else {
            return AnyView(button)
        }
    }

    private func compactRow(_ account: Account) -> some View {
        HStack(spacing: 9) {
            AvatarView(account: account, size: DesignSystem.Size.avatarSmall)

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

            Spacer(minLength: DesignSystem.Spacing.xs)

            if library.openAccountIDs[account.channel]?.contains(account.id) == true {
                WindowStatusIndicator(isOpen: true)
            }

            OpenAccountLabel()
        }
        .padding(7)
        .contentShape(Rectangle())
    }

    private func accountCard(_ account: Account) -> some View {
        VStack(alignment: .leading, spacing: DesignSystem.Spacing.md) {
            HStack(alignment: .top) {
                AvatarView(account: account, size: DesignSystem.Size.avatarMedium)
                Spacer()

                if library.openAccountIDs[account.channel]?.contains(account.id) == true {
                    WindowStatusIndicator(isOpen: true)
                }

                OpenAccountLabel()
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
        .frame(maxWidth: .infinity, minHeight: DesignSystem.Size.cardMinHeight, alignment: .topLeading)
        .contentShape(Rectangle())
        .help(account.profile.user_name ?? account.displayName)
    }

    // MARK: - Keyboard Shortcuts

    private func shortcutKey(for account: Account) -> KeyEquivalent? {
        guard let index = matches.firstIndex(where: { $0.id == account.id }), index < 9 else {
            return nil
        }
        // 1-based: Cmd+1 for first, Cmd+2 for second, etc.
        let key = Character(String(index + 1))
        return KeyEquivalent(key)
    }

    // MARK: - Actions

    private func submitSearch() {
        let searchQuery = query.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !searchQuery.isEmpty else { return }

        let exact = matches.filter {
            $0.profile.user_name?.caseInsensitiveCompare(searchQuery) == .orderedSame
        }
        let candidates = exact.isEmpty ? matches : exact

        if candidates.count == 1, let account = candidates.first {
            launch(for: account)
        }
    }

    private func launch(for account: Account, url: String? = nil) {
        guard library.readyChannels.contains(account.channel) else { return }

        // Track usage
        library.recordLaunch(accountID: account.id)

        do {
            try ChromeLaunchService.launch(account, url: url)
            status = ""
        } catch let error as ChromeLaunchError {
            status = error.localizedDescription

            // Show permission prompts for accessibility errors
            if case .switchProfileFailed(let reason) = error, reason == .accessibilityDisabled {
                handleAccessibilityError()
            }
        } catch {
            status = error.localizedDescription
        }
    }

    private func handleAccessibilityError() {
        hasAccessibilityPermission = AccessibilityHelper.hasPermission()
        if compact {
            showsAccessibilityPrompt = true
        } else {
            showsPermissionCheck = true
        }
    }

    private func refresh() {
        hasAccessibilityPermission = AccessibilityHelper.hasPermission()
        status = ""
        library.refresh()
    }

    private func refreshWindowAndStatus() {
        library.refreshWindowStatus()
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

        // Refresh in background, don't close the sheet
        Task {
            library.refresh(selectedFolder: url)
        }
    }
}

// MARK: - Chrome Folder Picker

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
