export type ChromeChannel = "stable" | "beta" | "dev" | "canary";

export interface Account {
  id: string;
  channel: ChromeChannel;
  profileDirectory: string;
  displayName: string;
  email: string | null;
  localName: string;
  menuTitle: string;
  windowProfileName: string;
  avatarData: string | null;
  searchText: string;
}

export interface LibrarySnapshot {
  accounts: Account[];
  readyChannels: ChromeChannel[];
  failedChannels: ChromeChannel[];
  blockedChannels: ChromeChannel[];
  openAccountIds: string[];
  unavailableWindowChannels: ChromeChannel[];
  accessibilityGranted: boolean;
  setupComplete: boolean;
  sortPreference: SortPreference;
}

export interface AppMeta {
  platform: "macos" | "windows" | "other";
  version: string;
  setupComplete: boolean;
  accessibilityRequired: boolean;
  accessibilityGranted: boolean;
  sortPreference: "email" | "frequency" | "recent";
}

export interface UsageStats {
  launchCounts: Record<string, number>;
  lastLaunched: Record<string, number>;
}

export interface AccountCheck {
  result: "usable" | "signInRequired" | "verificationRequired";
  date: number;
}

export type SortPreference = AppMeta["sortPreference"];
