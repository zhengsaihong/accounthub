<div align="center">
  <img src="logo.png" alt="AccountHub" width="120" height="120" />
  
  # AccountHub
  
  快速切换和启动 Chrome 浏览器中的多个账号
  
  [![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
  [![macOS 15.0+](https://img.shields.io/badge/macOS-15.0+-blue.svg)](https://www.apple.com/macos)
  
  [English](README.md) | [中文](README.zh.md)
</div>

## 为什么需要这个工具？

在日常工作中，很多人需要管理多个 Google 账号——用于不同的项目、客户或工作角色。然而 Chrome 浏览器本身存在几个痛点：

- **切换困难** - 在多个账号之间切换需要点击用户头像、选择账号，操作繁琐且耗时
- **无法搜索** - 账号列表没有搜索功能，当账号众多时难以快速定位
- **没有快捷方式** - 无法通过键盘快捷键快速打开特定账号
- **难以追踪** - 不知道哪些账号最常用，账号列表混乱无序

**AccountHub** 就是为了解决这些问题而生的。它让你可以像使用应用启动器一样管理和启动 Chrome 账号，从菜单栏秒速切换，还能用键盘快捷键快速打开常用账号。

## 功能

- 🔄 **快速切换** - 在 Chrome 中快速切换不同的账号
- 📋 **账号列表** - 显示所有已配置的 Chrome 账号和状态
- 🎨 **菜单栏** - 从菜单栏快速访问账号列表
- ⌨️ **快捷键** - Cmd+1 到 Cmd+9 快速启动账号
- 📊 **使用统计** - 记录和排序最常用/最近使用的账号
- 🔐 **权限检查** - 一键检查必要权限

## 系统要求

- macOS 15.0+
- Chrome, Chrome Beta, Chrome Dev 或 Chrome Canary

## 快速开始

1. 从 [Releases](../../releases) 下载最新版本
2. 拖入 Applications 文件夹
3. 首次运行时完成权限检查
4. 点击菜单栏图标或打开主窗口

## 权限

应用需要以下权限才能正常工作：

- **文件访问** - 读取 Chrome 配置文件和账号信息
- **辅助功能** - 在 Chrome 运行时切换账号窗口

## 排序方式

- **邮箱** - 按账号邮箱字母排序
- **最常用** - 按启动次数排序
- **最近使用** - 按最后使用时间排序

## 快捷键

- **Cmd+1 到 Cmd+9** - 快速打开搜索结果中的前 9 个账号

## 许可证

本项目采用 MIT 许可证开源。详见 [LICENSE](LICENSE) 文件。

## 致谢

Built with SwiftUI and ❤️
