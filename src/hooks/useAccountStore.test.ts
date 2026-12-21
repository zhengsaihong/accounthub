import { invoke } from "@tauri-apps/api/core";
import { beforeEach, expect, it, vi } from "vitest";
import type { AppMeta, LibrarySnapshot } from "../types";
import { useAccountStore } from "./useAccountStore";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const initial = useAccountStore.getState();
const meta: AppMeta = {
  platform: "macos", version: "2.0.0", setupComplete: false,
  accessibilityRequired: true, accessibilityGranted: true, sortPreference: "email",
};
const snapshot: LibrarySnapshot = {
  accounts: [], readyChannels: ["stable"], failedChannels: [], blockedChannels: [],
  openAccountIds: [], unavailableWindowChannels: [], accessibilityGranted: true,
  setupComplete: false, sortPreference: "email",
};
const ipc = vi.mocked(invoke);

beforeEach(() => {
  useAccountStore.setState(initial, true);
  ipc.mockReset();
});

it("keeps initialization retryable even when focus requests a scan", async () => {
  ipc.mockRejectedValueOnce(new Error("offline"));
  await initial.bootstrap();
  await initial.scan();
  expect(ipc).not.toHaveBeenCalledWith("scan_accounts");
  expect(useAccountStore.getState()).toMatchObject({ bootstrapped: false, status: "offline" });

  ipc.mockResolvedValueOnce(meta).mockResolvedValueOnce([])
    .mockResolvedValueOnce(initial.usage).mockResolvedValueOnce({})
    .mockResolvedValueOnce(snapshot).mockResolvedValueOnce(initial.usage).mockResolvedValueOnce({});
  await initial.bootstrap();
  expect(useAccountStore.getState()).toMatchObject({ meta, scanned: true, readyChannels: ["stable"], status: "" });
});

it("disables stale launch targets after a failed scan until a successful retry", async () => {
  useAccountStore.setState({ meta, readyChannels: ["stable"], openAccountIds: ["stable:Default"] });
  ipc.mockRejectedValueOnce("scan error");
  await initial.scan();
  expect(useAccountStore.getState()).toMatchObject({ scanFailed: true, readyChannels: [], openAccountIds: [] });
  ipc.mockResolvedValueOnce(snapshot).mockResolvedValueOnce(initial.usage).mockResolvedValueOnce({});
  await initial.scan();
  expect(useAccountStore.getState()).toMatchObject({ scanFailed: false, readyChannels: ["stable"], status: "" });
});

it("keeps the saved sort order when a write fails", async () => {
  ipc.mockRejectedValueOnce("save-failed");
  await initial.setSort("recent");
  expect(useAccountStore.getState()).toMatchObject({ sortPreference: "email", status: "save-failed" });
});

it("does not report setup complete until the write succeeds", async () => {
  useAccountStore.setState({ meta });
  ipc.mockRejectedValueOnce("save-failed").mockResolvedValueOnce(undefined);
  expect(await initial.completeSetup()).toBe(false);
  expect(useAccountStore.getState().meta?.setupComplete).toBe(false);
  expect(await initial.completeSetup()).toBe(true);
  expect(useAccountStore.getState().meta?.setupComplete).toBe(true);
});

it("keeps the previous check when recording fails", async () => {
  const checks = { "stable:Default": { result: "signInRequired", date: 1 } } as const;
  useAccountStore.setState({ checks });
  ipc.mockRejectedValueOnce("save-failed");
  await initial.recordCheck("stable:Default", "usable");
  expect(useAccountStore.getState()).toMatchObject({ checks, status: "save-failed" });
});
