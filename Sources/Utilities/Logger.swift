import Foundation
import os.log

enum LogCategory: String {
    case general, accounts, accessibility, launch, permissions
}

enum AppLogger {
    private static let subsystem = Bundle.main.bundleIdentifier ?? "chrome-account-launcher"

    private static func logger(for category: LogCategory) -> Logger {
        Logger(subsystem: subsystem, category: category.rawValue)
    }

    static func error(_ error: Error, context: String, category: LogCategory = .general) {
        logger(for: category).error("\(context, privacy: .public): \(error.localizedDescription, privacy: .public)")
    }

    static func info(_ message: String, category: LogCategory = .general) {
        logger(for: category).info("\(message, privacy: .public)")
    }

    static func debug(_ message: String, category: LogCategory = .general) {
        logger(for: category).debug("\(message, privacy: .public)")
    }
}
