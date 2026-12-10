import SwiftUI

enum DesignSystem {
    // MARK: - Colors
    enum Colors {
        static let accent = Color(red: 0.08, green: 0.49, blue: 0.43)
        static let accentOpacity = accent.opacity(0.10)
        static let accentBorder = accent.opacity(0.65)

        static let borderDefault = Color.primary.opacity(0.10)
        static let borderFocused = Color.primary.opacity(0.24)
        static let borderHovered = Color.primary.opacity(0.24)

        static let overlayPressed = Color.primary.opacity(0.09)
        static let overlayHovered = Color.primary.opacity(0.035)
    }

    // MARK: - Spacing
    enum Spacing {
        static let xs: CGFloat = 4
        static let sm: CGFloat = 8
        static let md: CGFloat = 12
        static let lg: CGFloat = 16
        static let xl: CGFloat = 20
        static let xxl: CGFloat = 24
    }

    // MARK: - Sizing
    enum Size {
        static let avatarSmall: CGFloat = 30
        static let avatarMedium: CGFloat = 42

        static let searchBarCompact: CGFloat = 36
        static let searchBarRegular: CGFloat = 44

        static let cardMinHeight: CGFloat = 116
        static let cardMinWidth: CGFloat = 218

        static let cornerRadius: CGFloat = 12
        static let cardCornerRadius: CGFloat = 14

        static let windowIndicatorSize: CGFloat = 7
    }

    // MARK: - Window Dimensions
    enum Window {
        static let compactWidth: CGFloat = 374
        static let compactHeight: CGFloat = 418

        static let minWidth: CGFloat = 420
        static let idealWidth: CGFloat = 780
        static let minHeight: CGFloat = 400
        static let idealHeight: CGFloat = 620

        static let aboutWidth: CGFloat = 360
        static let aboutHeight: CGFloat = 286

        static let permissionCheckWidth: CGFloat = 490
    }
}
