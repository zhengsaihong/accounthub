# AccountHub

在一个窗口里切换 Chrome 账号。macOS 和 Windows 使用同一套功能。

[English](README.md)

## 功能

- 读取 Chrome、Chrome Beta、Chrome Dev、Chrome Canary 的账号
- 按姓名或邮箱搜索，支持模糊匹配，完整邮箱优先
- macOS 用 Command+1–9、Windows 用 Ctrl+1–9 打开前 9 个结果
- 按邮箱、启动次数或最近使用排序
- 标出已经打开窗口的账号
- 记录 Google 状态：可正常使用、需要重新登录、需要验证
- macOS 提供菜单栏窗口，Windows 提供托盘窗口

## 打开方式

macOS 上，如果对应的 Chrome 已经在运行，AccountHub 会点击它的「个人资料」菜单。这需要辅助功能权限。否则使用 `--profile-directory` 启动。

Windows 上直接用 `--profile-directory` 打开或切到该账号，不需要辅助功能权限。

打开 Google 账号页时会带上网址，Chrome 会在所选账号里打开这个页面。

## 权限

第一次启动会进入权限检查。

- **Chrome 文件：** macOS 上选择 `~/Library/Application Support/Google`，或其中某一个 Chrome 文件夹。AccountHub 会记住这次授权，并用它读取 `Local State` 和头像。Windows 直接读取 `%LOCALAPPDATA%\Google`，只有读取失败时才需要手动选择。
- **辅助功能：** 仅 macOS。用来切换正在运行的 Chrome 窗口，并判断窗口是否打开。

## 开发

```bash
npm install
npm run tauri:dev
```

Rust 测试：

```bash
cd src-tauri && cargo test
```

打包需要系统 WebView（macOS 的 WKWebView，Windows 的 WebView2）、Rust 和 Node。

## 许可证

MIT，见 [LICENSE](LICENSE)。
