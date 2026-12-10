import SwiftUI

struct PermissionCheckView: View {
    @Binding var isPresented: Bool
    @Binding var didComplete: Bool
    let library: AccountLibrary
    @Binding var hasAccessibilityPermission: Bool
    let onRefresh: () -> Void
    let onChooseFolder: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: DesignSystem.Spacing.lg + 2) {
            Text("Permission Check")
                .font(.title2.bold())

            fileAccessSection
            Divider()
            accessibilitySection

            bottomBar
        }
        .padding(DesignSystem.Spacing.xxl)
        .frame(width: DesignSystem.Window.permissionCheckWidth)
    }

    private var fileAccessSection: some View {
        VStack(alignment: .leading, spacing: 7) {
            Label("Chrome File Access", systemImage: "folder")
                .font(.headline)

            Text("Reads local Chrome profiles and avatars to show your accounts.")
                .foregroundStyle(.secondary)

            fileAccessStatus
        }
    }

    @ViewBuilder
    private var fileAccessStatus: some View {
        if !library.hasScanned {
            ProgressView("Finding Chrome accounts…")
                .task {
                    // Initial scan when sheet opens
                    if !library.hasScanned {
                        library.refresh()
                    }
                }
        } else if library.readyChannels.isEmpty && library.failedChannels.isEmpty {
            Text("No Chrome data files found. Open Chrome once, then check again.")
                .foregroundStyle(.secondary)
        } else if library.failedChannels.isEmpty {
            Label("Readable", systemImage: "checkmark.circle.fill")
                .foregroundStyle(.green)
        } else {
            failedAccessView
        }
    }

    private var failedAccessView: some View {
        VStack(alignment: .leading, spacing: DesignSystem.Spacing.sm) {
            let summary: LocalizedStringKey = if library.blockedChannels.isEmpty {
                library.readyChannels.isEmpty ? "Read failed" : "Some Chrome data could not be read"
            } else {
                library.readyChannels.isEmpty ? "Access blocked" : "Some Chrome data access is blocked"
            }

            Label(summary, systemImage: "exclamationmark.circle")
                .foregroundStyle(.orange)

            Text("If automatic reading fails, choose the Chrome folder. The launcher will find the account data.")
                .foregroundStyle(.secondary)

            HStack {
                if !library.blockedChannels.isEmpty {
                    Button("Files and Folders Settings", action: AccessibilityHelper.openFileSettings)
                }
                Button("Choose Chrome Folder", action: onChooseFolder)
                    .disabled(library.isRefreshing)
            }
        }
    }

    private var accessibilitySection: some View {
        VStack(alignment: .leading, spacing: 7) {
            Label("Accessibility", systemImage: "accessibility")
                .font(.headline)

            Text("Switches to the correct Chrome window when Chrome is running.")
                .foregroundStyle(.secondary)

            if hasAccessibilityPermission {
                Label("Enabled", systemImage: "checkmark.circle.fill")
                    .foregroundStyle(.green)
            } else {
                HStack {
                    Label("Permission needed", systemImage: "exclamationmark.circle")
                        .foregroundStyle(.orange)
                    Spacer()
                    Button("Accessibility Settings", action: AccessibilityHelper.openAccessibilitySettings)
                }
            }
        }
    }

    private var bottomBar: some View {
        HStack {
            Button("Check Again", action: onRefresh)
                .disabled(library.isRefreshing)

            if library.isRefreshing && library.hasScanned {
                ProgressView()
                    .controlSize(.small)
            }

            Spacer()

            Button("Continue") {
                didComplete = true
                isPresented = false
            }
            .buttonStyle(.borderedProminent)
            .keyboardShortcut(.defaultAction)
            .disabled(!library.hasScanned)
        }
    }
}
