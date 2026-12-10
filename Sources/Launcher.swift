import SwiftUI
import AppKit

@main
enum LauncherMain {
    @MainActor
    static func main() {
        // Apply language setting before SwiftUI loads native resources
        applyLanguageSetting()
        Launcher.main()
    }

    @MainActor
    private static func applyLanguageSetting() {
        let primaryLanguage = Locale.preferredLanguages.first ?? "en"
        let language = Locale.Language(identifier: primaryLanguage)
        let appLanguage = language.languageCode?.identifier == "zh" ? primaryLanguage : "en"

        let defaults = UserDefaults.standard
        var arguments = defaults.volatileDomain(forName: UserDefaults.argumentDomain)
        arguments["AppleLanguages"] = [appLanguage]
        defaults.setVolatileDomain(arguments, forName: UserDefaults.argumentDomain)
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
            AccountListView(library: library)
        }
        .defaultSize(width: DesignSystem.Window.idealWidth, height: DesignSystem.Window.idealHeight)
        .commands { AboutCommand() }

        MenuBarExtra {
            AccountListView(library: library, compact: true)
        } label: {
            if let icon = Self.menuBarIcon {
                Image(nsImage: icon)
                    .renderingMode(.original)
                    .accessibilityLabel("Chrome Account Launcher")
            }
        }
        .menuBarExtraStyle(.window)

        Window("About Chrome Account Launcher", id: "about") {
            AboutView()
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
