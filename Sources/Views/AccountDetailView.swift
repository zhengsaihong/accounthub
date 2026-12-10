import SwiftUI

struct AccountDetailView: View {
    let account: Account
    let library: AccountLibrary
    let status: String
    let onBack: () -> Void
    let onRetry: () -> Void
    let onLaunch: (Account, String?) -> Void

    @AppStorage("accountChecks") private var accountCheckData = Data()

    private var checkKey: String {
        "\(account.profileDirectory):\(account.profile.user_name ?? "")"
    }

    private var canOpen: Bool {
        library.readyChannels.contains(account.channel)
    }

    private var currentCheck: AccountCheck? {
        (try? JSONDecoder().decode([String: AccountCheck].self, from: accountCheckData))?[checkKey]
    }

    private var windowStatus: WindowStatus {
        let windows = library.openAccountIDs[account.channel]
        if windows == nil || !library.readyChannels.contains(account.channel) {
            return .unavailable
        }
        return windows?.contains(account.id) == true ? .open : .closed
    }

    enum WindowStatus {
        case open, closed, unavailable

        var label: LocalizedStringKey {
            switch self {
            case .open: return "Window open"
            case .closed: return "No window detected"
            case .unavailable: return "Window status unavailable"
            }
        }

        var icon: String {
            self == .open ? "circle.fill" : "circle"
        }

        var color: Color {
            self == .open ? .green : Color.secondary
        }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: DesignSystem.Spacing.md) {
            Button {
                onBack()
            } label: {
                Label("Back to Accounts", systemImage: "chevron.left")
            }

            HStack(spacing: 10) {
                AvatarView(account: account, size: DesignSystem.Size.avatarMedium)
                VStack(alignment: .leading, spacing: 3) {
                    Text(account.displayName)
                        .font(.headline)
                    if let email = account.profile.user_name, !email.isEmpty {
                        Text(email)
                            .foregroundStyle(.secondary)
                            .textSelection(.enabled)
                    }
                }
            }

            LabeledContent("Chrome Profile", value: account.profile.localName)
            LabeledContent("Browser", value: account.channel.name)
            LabeledContent("Window Status") { windowStatusView }
            LabeledContent("Launch Count") {
                Text("\(library.launchCount(for: account.id))")
            }
            if let date = library.lastLaunchDate(for: account.id) {
                LabeledContent("Last Opened") {
                    Text(date, format: .dateTime.year().month().day().hour().minute())
                }
            }

            Divider()

            LabeledContent("Recorded Google Status") {
                Text(currentCheck?.result.label ?? "Not checked yet")
            }
            if let check = currentCheck {
                LabeledContent("Last Checked") {
                    Text(check.date, format: .dateTime.year().month().day().hour().minute())
                }
            }

            if library.failedChannels.contains(account.channel) {
                VStack(alignment: .leading, spacing: 4) {
                    Text("Refresh failed. Showing the previous list. Retry to open accounts.")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Button("Retry", action: onRetry)
                }
            } else if !status.isEmpty {
                Text(status)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            Button("Open Google Account Page") {
                onLaunch(account, "https://myaccount.google.com/")
            }
            .disabled(!canOpen)

            Menu("Record Check Result") {
                ForEach(AccountCheck.Result.allCases, id: \.self) { result in
                    Button(result.label) {
                        recordCheckResult(result)
                    }
                }
            }
            .disabled(!canOpen)

            Spacer(minLength: 0)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    }

    private var windowStatusView: some View {
        Label(windowStatus.label, systemImage: windowStatus.icon)
            .font(.caption2)
            .foregroundStyle(windowStatus.color)
            .fixedSize()
    }

    private func recordCheckResult(_ result: AccountCheck.Result) {
        var checks = (try? JSONDecoder().decode([String: AccountCheck].self, from: accountCheckData)) ?? [:]
        checks[checkKey] = AccountCheck(result: result, date: .now)
        if let updated = try? JSONEncoder().encode(checks) {
            accountCheckData = updated
        }
    }
}
