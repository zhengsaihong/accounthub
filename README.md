# AccountHub

Switch between Chrome profiles from one window. The same app runs on macOS and Windows.

[中文](README.zh.md)

## What it does

- Lists accounts from Chrome, Chrome Beta, Chrome Dev, and Chrome Canary
- Searches by name or email, including fuzzy matches, and puts an exact email first
- Opens the first nine results with Command+1–9 on macOS or Ctrl+1–9 on Windows
- Sorts by email, launch count, or last launch
- Shows which accounts already have a Chrome window open
- Remembers a manual Google sign-in check: usable, sign-in required, or verification required
- Keeps a menu-bar window on macOS and a tray window on Windows

## How a profile opens

On macOS, if that Chrome channel is already running, AccountHub presses its Profiles menu item. That needs Accessibility permission. Otherwise it starts Chrome with `--profile-directory`.

On Windows, Chrome is started or focused with `--profile-directory`. Windows does not ask for an accessibility permission.

Opening the Google Account page always passes the URL through, so Chrome opens that page in the selected profile.

## Permissions

The first launch asks for a permission check.

- **Chrome files:** On macOS, choose `~/Library/Application Support/Google` or one Chrome folder inside it. AccountHub remembers that permission and uses it to read `Local State` and profile pictures. On Windows, it reads `%LOCALAPPDATA%\Google` directly; choose a folder only if that read fails.
- **Accessibility:** macOS only. It is used to switch the running Chrome window and to see which windows are open.

## Develop

```bash
npm install
npm run tauri:dev
```

Rust tests:

```bash
cd src-tauri && cargo test
```

A packaged app needs the platform WebView (WKWebView on macOS, WebView2 on Windows), Rust, and Node.

## License

MIT. See [LICENSE](LICENSE).
