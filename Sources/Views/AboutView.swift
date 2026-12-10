import SwiftUI

struct AboutView: View {
    var body: some View {
        VStack(spacing: 0) {
            Image(nsImage: NSApp.applicationIconImage)
                .resizable()
                .frame(width: 86, height: 86)
                .accessibilityHidden(true)

            Text("Chrome Account Launcher")
                .font(.title2.bold())
                .padding(.top, 10)

            Text("Version \(appVersion)")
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
        .frame(width: DesignSystem.Window.aboutWidth, height: DesignSystem.Window.aboutHeight)
    }

    private var appVersion: String {
        Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
    }
}
