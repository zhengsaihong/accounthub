// TypeScript type definitions mirroring Rust models

export type ChromeChannel = 'stable' | 'beta' | 'dev' | 'canary';

export interface Account {
  id: string;
  profileDirectory: string;
  channel: ChromeChannel;
  displayName: string;
  email?: string;
  avatarData?: string;
  localName: string;
  searchText: string;
}

export type SortPreference = 'Email' | 'Frequency' | 'Recent';

export interface SortOption {
  value: SortPreference;
  label: string;
}

export interface ScanResult {
  accounts: Account[];
  readyChannels: ChromeChannel[];
  failedChannels: ChromeChannel[];
  blockedChannels: ChromeChannel[];
  errors: string[];
}

export interface UsageStats {
  launchCounts: Record<string, number>;
  lastLaunched: Record<string, string>; // ISO date string
}

export type AppStatus = 'idle' | 'scanning' | 'launching' | 'error';
