import { invoke } from "@tauri-apps/api/core";
import { create } from "zustand";
import { errorText } from "../i18n";
import type { Account, AccountCheck, AppMeta, ChromeChannel, LibrarySnapshot, SortPreference, UsageStats } from "../types";

interface AccountStore {
  meta: AppMeta | null;
  accounts: Account[];
  readyChannels: ChromeChannel[];
  failedChannels: ChromeChannel[];
  blockedChannels: ChromeChannel[];
  openAccountIds: string[];
  unavailableWindowChannels: ChromeChannel[];
  usage: UsageStats;
  checks: Record<string, AccountCheck>;
  sortPreference: SortPreference;
  scanning: boolean;
  scanned: boolean;
  scanFailed: boolean;
  status: string;
  bootstrapped: boolean;
  scanAgain: boolean;
  bootstrap: () => Promise<void>;
  scan: () => Promise<void>;
  launch: (accountId: string, url?: string) => Promise<void>;
  setSort: (preference: SortPreference) => Promise<void>;
  chooseFolder: () => Promise<boolean>;
  completeSetup: () => Promise<boolean>;
  recordCheck: (key: string, result: AccountCheck["result"]) => Promise<void>;
  refreshMeta: () => Promise<void>;
  clearStatus: () => void;
}

const emptyUsage: UsageStats = { launchCounts: {}, lastLaunched: {} };

export const useAccountStore = create<AccountStore>((set, get) => ({
  meta: null,
  accounts: [],
  readyChannels: [],
  failedChannels: [],
  blockedChannels: [],
  openAccountIds: [],
  unavailableWindowChannels: [],
  usage: emptyUsage,
  checks: {},
  sortPreference: "email",
  scanning: false,
  scanned: false,
  scanFailed: false,
  status: "",
  bootstrapped: false,
  scanAgain: false,

  bootstrap: async () => {
    if (get().bootstrapped) return;
    set({ bootstrapped: true, status: "" });
    try {
      const [meta, accounts, usage, checks] = await Promise.all([
        invoke<AppMeta>("app_meta"),
        invoke<Account[]>("cached_accounts"),
        invoke<UsageStats>("get_usage_stats"),
        invoke<Record<string, AccountCheck>>("get_account_checks"),
      ]);
      set({
        meta,
        accounts,
        usage,
        checks,
        sortPreference: meta.sortPreference,
        status: "",
      });
      await get().scan();
    } catch (error) {
      set({ bootstrapped: false, status: errorText(error) });
    }
  },

  scan: async () => {
    if (!get().meta) return;
    if (get().scanning) {
      set({ scanAgain: true });
      return;
    }
    set({ scanning: true, scanAgain: false });
    try {
      const snapshot = await invoke<LibrarySnapshot>("scan_accounts");
      const [usage, checks] = await Promise.all([
        invoke<UsageStats>("get_usage_stats"),
        invoke<Record<string, AccountCheck>>("get_account_checks"),
      ]);
      const meta = get().meta;
      set({
        accounts: snapshot.accounts,
        readyChannels: snapshot.readyChannels,
        failedChannels: snapshot.failedChannels,
        blockedChannels: snapshot.blockedChannels,
        openAccountIds: snapshot.openAccountIds,
        unavailableWindowChannels: snapshot.unavailableWindowChannels,
        usage,
        checks,
        sortPreference: snapshot.sortPreference,
        scanning: false,
        scanned: true,
        scanFailed: false,
        status: "",
        meta: meta
          ? {
              ...meta,
              accessibilityGranted: snapshot.accessibilityGranted,
              setupComplete: snapshot.setupComplete,
              sortPreference: snapshot.sortPreference,
            }
          : meta,
      });
    } catch (error) {
      set({
        scanning: false, scanned: true, scanFailed: true, status: errorText(error),
        readyChannels: [], openAccountIds: [], failedChannels: [], blockedChannels: [],
      });
    }
    if (get().scanAgain) {
      set({ scanAgain: false });
      await get().scan();
    }
  },

  launch: async (accountId, url) => {
    try {
      await invoke("launch_account", { accountId, url: url ?? null });
      const usage = await invoke<UsageStats>("get_usage_stats");
      set({ usage, status: "" });
    } catch (error) {
      const usage = await invoke<UsageStats>("get_usage_stats").catch(() => get().usage);
      set({ usage, status: errorText(error) });
    }
  },

  setSort: async (preference) => {
    try {
      await invoke("set_sort_preference", { preference });
      set({ sortPreference: preference, status: "" });
    } catch (error) {
      set({ status: errorText(error) });
    }
  },

  chooseFolder: async () => {
    try {
      const picked = await invoke<boolean>("choose_chrome_folder");
      if (picked) await get().scan();
      return picked;
    } catch (error) {
      set({ status: errorText(error) });
      return false;
    }
  },

  completeSetup: async () => {
    try {
      await invoke("complete_setup");
      const meta = get().meta;
      if (meta) set({ meta: { ...meta, setupComplete: true }, status: "" });
      return true;
    } catch (error) {
      set({ status: errorText(error) });
      return false;
    }
  },

  recordCheck: async (key, result) => {
    try {
      const checks = await invoke<Record<string, AccountCheck>>("record_account_check", { key, result });
      set({ checks, status: "" });
    } catch (error) {
      set({ status: errorText(error) });
    }
  },

  refreshMeta: async () => {
    const meta = await invoke<AppMeta>("app_meta");
    set({ meta, sortPreference: meta.sortPreference });
  },

  clearStatus: () => set({ status: "" }),
}));
