import { invoke } from '@tauri-apps/api/core';
import { create } from 'zustand';
import type { Account, ScanResult, SortPreference, UsageStats } from '../types';

interface AccountStore {
  accounts: Account[];
  readyChannels: string[];
  failedChannels: string[];
  blockedChannels: string[];
  usageStats: UsageStats;
  sortPreference: SortPreference;
  isScanning: boolean;
  statusMessage: string;
  hasScanned: boolean;

  scan: (force?: boolean) => Promise<void>;
  launch: (accountId: string, url?: string) => Promise<void>;
  setSortPreference: (pref: SortPreference) => void;
  clearStatus: () => void;
  launchCount: (accountId: string) => number;
  lastLaunch: (accountId: string) => Date | null;
}

export const useAccountStore = create<AccountStore>((set, get) => ({
  accounts: [],
  readyChannels: [],
  failedChannels: [],
  blockedChannels: [],
  usageStats: { launchCounts: {}, lastLaunched: {} },
  sortPreference: 'Email',
  isScanning: false,
  statusMessage: '',
  hasScanned: false,

  scan: async (force = false) => {
    set({ isScanning: true, statusMessage: '' });
    try {
      const result: ScanResult = await invoke('scan_accounts', { force });
      const stats: UsageStats = await invoke('get_usage_stats');

      set({
        accounts: result.accounts,
        readyChannels: result.readyChannels,
        failedChannels: result.failedChannels,
        blockedChannels: result.blockedChannels,
        usageStats: stats,
        isScanning: false,
        hasScanned: true,
        // Show first error detail in status so we can debug
        statusMessage: result.errors?.length ? result.errors.join(' | ') : '',
      });
    } catch (err) {
      set({
        isScanning: false,
        statusMessage: String(err),
        hasScanned: true,
      });
    }
  },

  launch: async (accountId: string, url?: string) => {
    try {
      await invoke('launch_account', { accountId, url: url ?? null });
      // Refresh usage stats after launch
      const stats: UsageStats = await invoke('get_usage_stats');
      set({ usageStats: stats, statusMessage: '' });
    } catch (err) {
      set({ statusMessage: String(err) });
    }
  },

  setSortPreference: (pref) => set({ sortPreference: pref }),
  clearStatus: () => set({ statusMessage: '' }),

  launchCount: (accountId) => get().usageStats.launchCounts[accountId] ?? 0,
  lastLaunch: (accountId) => {
    const val = get().usageStats.lastLaunched[accountId];
    return val ? new Date(val) : null;
  },
}));
