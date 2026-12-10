import SwiftUI
import AppKit

// MARK: - Avatar View

struct AvatarView: View {
    let account: Account
    let size: CGFloat

    var body: some View {
        Group {
            if let data = account.avatarData, let image = NSImage(data: data) {
                Image(nsImage: image)
                    .resizable()
                    .scaledToFill()
            } else {
                Image(systemName: "person.crop.circle.fill")
                    .resizable()
                    .foregroundStyle(.secondary)
            }
        }
        .frame(width: size, height: size)
        .clipShape(Circle())
        .overlay {
            Circle().strokeBorder(Color.primary.opacity(0.08))
        }
        .accessibilityHidden(true)
    }
}

// MARK: - Search Bar

struct SearchBarView: View {
    @Binding var query: String
    @FocusState.Binding var isFocused: Bool
    let isCompact: Bool
    let onSubmit: () -> Void

    var body: some View {
        HStack(spacing: 10) {
            Image(systemName: "magnifyingglass")
                .foregroundStyle(.secondary)

            TextField("Search by email or name", text: $query)
                .textFieldStyle(.plain)
                .font(.system(size: 15))
                .focused($isFocused)
                .onSubmit(onSubmit)

            if !query.isEmpty {
                Button {
                    query = ""
                    isFocused = true
                } label: {
                    Image(systemName: "xmark.circle.fill")
                        .foregroundStyle(.secondary)
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Clear Search")
            }
        }
        .padding(.horizontal, 14)
        .frame(height: isCompact ? DesignSystem.Size.searchBarCompact : DesignSystem.Size.searchBarRegular)
        .background(Color(nsColor: .controlBackgroundColor), in: RoundedRectangle(cornerRadius: DesignSystem.Size.cornerRadius))
        .overlay {
            RoundedRectangle(cornerRadius: DesignSystem.Size.cornerRadius)
                .strokeBorder(isFocused ? DesignSystem.Colors.accentBorder : DesignSystem.Colors.borderDefault)
                .allowsHitTesting(false)
        }
    }
}

// MARK: - Window Status Indicator

struct WindowStatusIndicator: View {
    let isOpen: Bool
    let size: CGFloat = DesignSystem.Size.windowIndicatorSize

    var body: some View {
        Circle()
            .fill(.green)
            .frame(width: size, height: size)
            .help("Window open")
            .accessibilityLabel("Window open")
            .opacity(isOpen ? 1 : 0)
    }
}

// MARK: - Open Account Label

struct OpenAccountLabel: View {
    var body: some View {
        Label("Open", systemImage: "arrow.up.right")
            .font(.caption.weight(.semibold))
            .foregroundStyle(DesignSystem.Colors.accent)
            .padding(.horizontal, 8)
            .padding(.vertical, 5)
            .background(DesignSystem.Colors.accentOpacity, in: Capsule())
            .fixedSize()
    }
}

// MARK: - Account Card Style

struct AccountCardStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        Card(label: configuration.label, pressed: configuration.isPressed)
    }

    private struct Card<Label: View>: View {
        let label: Label
        let pressed: Bool
        @State private var hovered = false

        var body: some View {
            let shape = RoundedRectangle(cornerRadius: DesignSystem.Size.cardCornerRadius)
            label
                .background(Color(nsColor: .controlBackgroundColor), in: shape)
                .background(.background, in: shape)
                .overlay {
                    shape.strokeBorder(
                        Color.primary.opacity(hovered ? 0.24 : 0.10)
                    )
                    .allowsHitTesting(false)
                }
                .overlay {
                    shape.fill(
                        Color.primary.opacity(
                            pressed ? 0.09 : hovered ? 0.035 : 0
                        )
                    )
                    .allowsHitTesting(false)
                }
                .onHover { hovered = $0 }
        }
    }
}
