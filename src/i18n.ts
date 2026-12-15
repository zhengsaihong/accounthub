export type Copy = {
  title: string
  search: string
  clear: string
  all: (count: number) => string
  results: (count: number) => string
  none: string
  noMatch: string
  finding: string
  detailsHint: string
  open: string
  windowOpen: string
  permissions: string
  sort: string
  sortEmail: string
  sortFrequency: string
  sortRecent: string
  openMain: string
  details: string
  back: string
  profile: string
  browser: string
  windowStatus: string
  launchCount: string
  lastOpened: string
  recorded: string
  notChecked: string
  lastChecked: string
  openGoogle: string
  recordCheck: string
  usable: string
  signIn: string
  verification: string
  statusOpen: string
  statusClosed: string
  statusUnavailable: string
  retry: string
  refreshFailedDetail: string
  accessibilityNeeded: string
  openSettings: string
  allowAccessibility: string
  later: string
  accessibilityExplain: string
  couldNotRefresh: string
  couldNotRefreshSome: string
  cachedUntilRefresh: string
  permissionCheck: string
  fileAccess: string
  fileAccessDesc: string
  noChrome: string
  readable: string
  accessBlocked: string
  readFailed: string
  someReadFailed: string
  someBlocked: string
  fileSettings: string
  accessibility: string
  accessibilityDesc: string
  enabled: string
  permissionNeeded: string
  accessibilitySettings: string
  checkAgain: string
  continue: string
  chooseFolder: string
  chooseFolderHelp: string
  windowsAccessibility: string
  aboutTitle: string
  aboutBody: string
  version: (version: string) => string
  executableMissing: (name: string) => string
  processFailed: (message: string) => string
  profileNotInMenu: string
  actionFailed: string
  channelNotReady: string
  accountNotFound: string
  invalidUrl: string
  saveFailed: string
  launchCountValue: (count: number) => string
}

const zh: Copy = {
  title: "Google 账号",
  search: "搜索邮箱或名称",
  clear: "清除搜索",
  all: (count) => `全部账号 · ${count}`,
  results: (count) => `搜索结果 · ${count}`,
  none: "暂无账号",
  noMatch: "没有匹配的账号",
  finding: "正在查找本机 Chrome 账号…",
  detailsHint: "右键点击账号查看详情",
  open: "打开",
  windowOpen: "窗口已打开",
  permissions: "权限",
  sort: "排序",
  sortEmail: "邮箱",
  sortFrequency: "最常用",
  sortRecent: "最近使用",
  openMain: "打开主窗口",
  details: "账号详情",
  back: "返回账号列表",
  profile: "Chrome 配置文件",
  browser: "浏览器",
  windowStatus: "窗口状态",
  launchCount: "启动次数",
  lastOpened: "上次打开",
  recorded: "已记录的 Google 状态",
  notChecked: "尚未检查",
  lastChecked: "上次检查",
  openGoogle: "打开 Google 账号页",
  recordCheck: "记录检查结果",
  usable: "可正常使用",
  signIn: "需要重新登录",
  verification: "需要验证",
  statusOpen: "窗口已打开",
  statusClosed: "未检测到窗口",
  statusUnavailable: "无法读取窗口状态",
  retry: "重试",
  refreshFailedDetail: "刷新失败，当前显示上次读取的列表。请重试后再打开账号。",
  accessibilityNeeded: "切换 Chrome 窗口需要辅助功能权限。",
  openSettings: "打开系统设置",
  allowAccessibility: "开启辅助功能权限",
  later: "稍后",
  accessibilityExplain: "AccountHub 需要辅助功能权限，才能切到所选账号的 Chrome 窗口。请在「隐私与安全性 → 辅助功能」中打开 AccountHub 的开关。",
  couldNotRefresh: "无法刷新 Chrome 账号。",
  couldNotRefreshSome: "部分 Chrome 账号无法刷新。",
  cachedUntilRefresh: "这些浏览器的账号显示上次缓存的列表，刷新成功后即可打开。",
  permissionCheck: "权限检查",
  fileAccess: "Chrome 文件访问",
  fileAccessDesc: "读取本机 Chrome 的账号资料和头像。",
  noChrome: "未找到 Chrome 数据文件。请先打开一次 Chrome，再重新检查。",
  readable: "可读取",
  accessBlocked: "访问受限",
  readFailed: "读取失败",
  someReadFailed: "部分 Chrome 资料读取失败",
  someBlocked: "部分 Chrome 资料访问受限",
  fileSettings: "文件与文件夹设置",
  accessibility: "辅助功能",
  accessibilityDesc: "用于切换到正在运行的 Chrome 账号窗口。",
  enabled: "已开启",
  permissionNeeded: "待开启",
  accessibilitySettings: "辅助功能设置",
  checkAgain: "重新检查",
  continue: "继续",
  chooseFolder: "选择 Chrome 文件夹",
  chooseFolderHelp: "自动读取失败时，选中 Chrome 文件夹，启动器会自动查找账号资料。",
  windowsAccessibility: "Windows 不需要单独的辅助功能权限，AccountHub 会直接打开对应的 Chrome 账号。",
  aboutTitle: "关于 AccountHub",
  aboutBody: "在多个 Chrome 账号之间快速切换",
  version: (version) => `版本 ${version}`,
  executableMissing: (name) => `找不到 ${name}。请确认它已安装。`,
  processFailed: (message) => `无法启动 Chrome：${message}`,
  profileNotInMenu: "Chrome 的「个人资料」菜单中无法唯一定位该账号。请确认资料名称后重试。",
  actionFailed: "Chrome 未能切换到该账号。请关闭浏览器中打开的菜单或弹窗后重试。",
  channelNotReady: "刷新失败，当前显示上次读取的列表。请重试后再打开账号。",
  accountNotFound: "找不到这个账号，请重新扫描。",
  invalidUrl: "只能打开 HTTP 或 HTTPS 网页。",
  saveFailed: "保存失败，请检查磁盘空间和写入权限后重试。",
  launchCountValue: (count) => `${count}`,
}

const en: Copy = {
  title: "Google Accounts",
  search: "Search by email or name",
  clear: "Clear Search",
  all: (count) => `All Accounts · ${count}`,
  results: (count) => `Search Results · ${count}`,
  none: "No accounts",
  noMatch: "No matching accounts",
  finding: "Finding Chrome accounts…",
  detailsHint: "Right-click an account for details",
  open: "Open",
  windowOpen: "Window open",
  permissions: "Permissions",
  sort: "Sort",
  sortEmail: "Email",
  sortFrequency: "Most Used",
  sortRecent: "Recent",
  openMain: "Open Main Window",
  details: "Account Details",
  back: "Back to Accounts",
  profile: "Chrome Profile",
  browser: "Browser",
  windowStatus: "Window Status",
  launchCount: "Launch Count",
  lastOpened: "Last Opened",
  recorded: "Recorded Google Status",
  notChecked: "Not checked yet",
  lastChecked: "Last Checked",
  openGoogle: "Open Google Account Page",
  recordCheck: "Record Check Result",
  usable: "Usable",
  signIn: "Sign-in required",
  verification: "Verification required",
  statusOpen: "Window open",
  statusClosed: "No window detected",
  statusUnavailable: "Window status unavailable",
  retry: "Retry",
  refreshFailedDetail: "Refresh failed. Showing the previous list. Retry to open accounts.",
  accessibilityNeeded: "Accessibility access is needed to switch Chrome windows.",
  openSettings: "Open System Settings",
  allowAccessibility: "Allow Accessibility Access",
  later: "Later",
  accessibilityExplain: "AccountHub uses Accessibility to switch to the selected Chrome window. In System Settings, turn on AccountHub under Privacy & Security → Accessibility.",
  couldNotRefresh: "Could not refresh Chrome accounts.",
  couldNotRefreshSome: "Could not refresh some Chrome accounts.",
  cachedUntilRefresh: "Cached accounts from those browsers are unavailable until refresh succeeds.",
  permissionCheck: "Permission Check",
  fileAccess: "Chrome File Access",
  fileAccessDesc: "Reads local Chrome profiles and avatars to show your accounts.",
  noChrome: "No Chrome data files found. Open Chrome once, then check again.",
  readable: "Readable",
  accessBlocked: "Access blocked",
  readFailed: "Read failed",
  someReadFailed: "Some Chrome data could not be read",
  someBlocked: "Some Chrome data access is blocked",
  fileSettings: "Files and Folders Settings",
  accessibility: "Accessibility",
  accessibilityDesc: "Switches to the correct Chrome window when Chrome is running.",
  enabled: "Enabled",
  permissionNeeded: "Permission needed",
  accessibilitySettings: "Accessibility Settings",
  checkAgain: "Check Again",
  continue: "Continue",
  chooseFolder: "Choose Chrome Folder",
  chooseFolderHelp: "If automatic reading fails, choose the Chrome folder. The launcher will find the account data.",
  windowsAccessibility: "Windows does not ask for a separate accessibility permission. AccountHub opens the Chrome profile directly.",
  aboutTitle: "About AccountHub",
  aboutBody: "Quickly switch between Chrome accounts",
  version: (version) => `Version ${version}`,
  executableMissing: (name) => `Could not find ${name}. Make sure it is installed.`,
  processFailed: (message) => `Failed to start Chrome: ${message}`,
  profileNotInMenu: "Could not identify this account in the Chrome Profiles menu. Check the profile name and try again.",
  actionFailed: "Chrome could not switch profiles. Close any open Chrome menus or dialogs and try again.",
  channelNotReady: "Refresh failed. Showing the previous list. Retry to open accounts.",
  accountNotFound: "Account not found. Refresh and try again.",
  invalidUrl: "Only HTTP and HTTPS pages can be opened.",
  saveFailed: "Could not save. Check disk space and write permissions, then try again.",
  launchCountValue: (count) => `${count}`,
}

export function useCopy(): Copy {
  return navigator.language.toLowerCase().startsWith("zh") ? zh : en
}

export function channelName(channel: string): string {
  switch (channel) {
    case "beta": return "Chrome Beta"
    case "dev": return "Chrome Dev"
    case "canary": return "Chrome Canary"
    default: return "Chrome"
  }
}

export function errorText(error: unknown): string {
  if (typeof error === "string") return error
  if (error instanceof Error) return error.message
  return String(error)
}

export function launchError(copy: Copy, code: string): string {
  if (code === "save-failed") return copy.saveFailed
  const executable = code.indexOf("executable-not-found:")
  if (executable >= 0) return copy.executableMissing(code.slice(executable + "executable-not-found:".length))
  const process = code.indexOf("process-start-failed:")
  if (process >= 0) return copy.processFailed(code.slice(process + "process-start-failed:".length))
  if (code.includes("accessibility-disabled")) return copy.accessibilityNeeded
  if (code.includes("profile-not-in-menu")) return copy.profileNotInMenu
  if (code.includes("action-failed")) return copy.actionFailed
  if (code.includes("channel-not-ready")) return copy.channelNotReady
  if (code.includes("account-not-found")) return copy.accountNotFound
  if (code.includes("invalid-url")) return copy.invalidUrl
  return code
}
