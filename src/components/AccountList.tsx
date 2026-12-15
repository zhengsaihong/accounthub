import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useMemo, useRef, useState } from "react";
import { useAccountStore } from "../hooks/useAccountStore";
import { channelName, launchError, useCopy } from "../i18n";
import { searchAccounts, singleLaunchTarget, sortAccounts } from "../search";
import type { Account, SortPreference } from "../types";
import { About } from "./About";
import { AccountDetail } from "./AccountDetail";
import { Avatar } from "./Avatar";
import { PermissionCheck } from "./PermissionCheck";

declare global {
  interface Window {
    __ACCOUNTHUB_VIEW__?: string;
  }
}

const compact = window.__ACCOUNTHUB_VIEW__ === "compact";

export function AccountList() {
  const copy = useCopy();
  const searchRef = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");
  const [focused, setFocused] = useState(false);
  const [detailId, setDetailId] = useState<string | null>(null);
  const [menu, setMenu] = useState<{ x: number; y: number; id: string } | null>(null);
  const [permissionsRequested, setShowPermissions] = useState(false);
  const [showAbout, setShowAbout] = useState(false);
  const [accessibilityPrompt, setAccessibilityPrompt] = useState(false);
  const [windowFocused, setWindowFocused] = useState(true);
  const store = useAccountStore();
  const showPermissions = permissionsRequested || (!compact && store.meta?.setupComplete === false);

  useEffect(() => {
    void useAccountStore.getState().bootstrap();
    const unlisten = listen("show-about", () => setShowAbout(true));
    const focus = getCurrentWindow().onFocusChanged(({ payload }) => {
      setWindowFocused(payload);
      if (payload) void useAccountStore.getState().scan();
    });
    return () => {
      void unlisten.then((stop) => stop());
      void focus.then((stop) => stop());
    };
  }, []);

  const sorted = useMemo(
    () => sortAccounts(store.accounts, store.sortPreference, store.usage),
    [store.accounts, store.sortPreference, store.usage],
  );
  const matches = useMemo(() => searchAccounts(query, sorted), [query, sorted]);
  const multipleChannels = new Set(store.accounts.map((account) => account.channel)).size > 1;
  const detail = store.accounts.find((account) => account.id === detailId) ?? null;
  const permissionsOk = store.scanned && store.readyChannels.length > 0 && store.failedChannels.length === 0 && (!store.meta?.accessibilityRequired || store.meta.accessibilityGranted);
  const status = store.status ? launchError(copy, store.status) : "";
  const bootstrapFailed = !store.bootstrapped && !store.meta && Boolean(store.status);
  const modalOpen = showPermissions || showAbout || accessibilityPrompt;

  useEffect(() => {
    if (!modalOpen && !detail) searchRef.current?.focus();
  }, [modalOpen, detail]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (compact && event.key === "Escape") {
        void invoke("hide_compact_window");
        return;
      }
      const platform = useAccountStore.getState().meta?.platform;
      const shortcut = platform === "windows" ? event.ctrlKey && !event.metaKey : event.metaKey && !event.ctrlKey;
      if (modalOpen || menu || detail || !shortcut || event.altKey || event.shiftKey || event.repeat || event.isComposing) return;
      if (event.key < "1" || event.key > "9") return;
      const account = matches[Number(event.key) - 1];
      if (!account) return;
      event.preventDefault();
      void launch(account);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [matches, detail, modalOpen, menu]);

  async function launch(account: Account, url?: string) {
    const current = useAccountStore.getState();
    if (!current.readyChannels.includes(account.channel)) return;
    await current.launch(account.id, url);
    const next = useAccountStore.getState().status;
    if (next.includes("accessibility-disabled")) {
      if (compact) setAccessibilityPrompt(true);
      else setShowPermissions(true);
    }
  }

  function submitSearch() {
    const target = singleLaunchTarget(query, matches);
    if (target) void launch(target);
  }

  return (
    <main className={compact ? `app compact${windowFocused ? "" : " inactive"}` : "app"} onMouseDown={() => setMenu(null)}>
      <header>
        <h1>{copy.title}</h1>
        {compact ? (
          <button type="button" onClick={() => void invoke("show_main_window")}>{copy.openMain}</button>
        ) : (
          <div className="row" inert={!store.meta || modalOpen}>
            <SortMenu copy={copy} value={store.sortPreference} onChange={(value) => void store.setSort(value)} />
            {!permissionsOk && (
              <button type="button" onClick={() => { setShowPermissions(true); void store.scan(); }}>{copy.permissions}</button>
            )}
            <button className="icon-button" type="button" aria-label={copy.aboutTitle} onClick={() => setShowAbout(true)}>i</button>
          </div>
        )}
      </header>

      {detail ? (
        <AccountDetail account={detail} copy={copy} status={status} onBack={() => setDetailId(null)} onLaunch={(account, url) => void launch(account, url)} />
      ) : (
        <>
          <label className={focused ? "search focused" : "search"}>
            <span aria-hidden="true">⌕</span>
            <input
              ref={searchRef}
              value={query}
              placeholder={copy.search}
              onChange={(event) => setQuery(event.target.value)}
              onFocus={() => setFocused(true)}
              onBlur={() => setFocused(false)}
              onKeyDown={(event) => { if (event.key === "Enter" && !event.nativeEvent.isComposing && !event.repeat && !modalOpen && !menu) submitSearch(); }}
            />
            {query && <button type="button" aria-label={copy.clear} onClick={() => { setQuery(""); searchRef.current?.focus(); }}>×</button>}
          </label>
          {(status || store.scanFailed) && (
            <div className="status">
              <span>{store.scanFailed ? copy.couldNotRefresh : status}</span>
              {bootstrapFailed && <button type="button" onClick={() => void store.bootstrap()}>{copy.retry}</button>}
              {store.scanFailed && <button type="button" disabled={store.scanning} onClick={() => void store.scan()}>{copy.retry}</button>}
            </div>
          )}
          {store.meta?.accessibilityRequired && !store.meta.accessibilityGranted && (
            <div className="banner">
              <span>{copy.accessibilityNeeded}</span>
              <button type="button" onClick={() => compact ? void invoke("open_accessibility_settings") : setShowPermissions(true)}>
                {compact ? copy.openSettings : copy.permissionCheck}
              </button>
            </div>
          )}
          {store.failedChannels.length > 0 && (
            <div className="banner">
              <span>{store.readyChannels.length === 0 ? copy.couldNotRefresh : copy.couldNotRefreshSome}</span>
              {store.accounts.some((account) => store.failedChannels.includes(account.channel)) && <p>{copy.cachedUntilRefresh}</p>}
              <button type="button" disabled={store.scanning} onClick={() => void store.scan()}>{copy.retry}</button>
            </div>
          )}
          <div className="count-row">
            <strong>{query.trim() ? copy.results(matches.length) : copy.all(store.accounts.length)}</strong>
            {matches.length > 0 && <span>{copy.detailsHint}</span>}
          </div>
          <section className="results">
            {store.scanning && store.accounts.length === 0 ? (
              <p className="empty">{copy.finding}</p>
            ) : matches.length === 0 ? (
              <p className="empty">{store.accounts.length === 0 ? copy.none : copy.noMatch}</p>
            ) : (
              <div className={compact ? "list" : "grid"}>
                {matches.map((account) => {
                  const ready = store.readyChannels.includes(account.channel);
                  const open = store.openAccountIds.includes(account.id);
                  return (
                    <button
                      key={account.id}
                      type="button"
                      className="card"
                      disabled={!ready}
                      title={account.email ?? account.displayName}
                      onClick={() => void launch(account)}
                      onContextMenu={(event) => { event.preventDefault(); setMenu({ x: event.clientX, y: event.clientY, id: account.id }); }}
                    >
                      <span className="card-top">
                        <Avatar account={account} size={compact ? 30 : 42} />
                        {open && <i className="dot" title={copy.windowOpen} />}
                        <em>{copy.open}</em>
                      </span>
                      <strong>{account.displayName}</strong>
                      {account.email && account.email.localeCompare(account.displayName, undefined, { sensitivity: "accent" }) !== 0 && <small>{account.email}</small>}
                      {multipleChannels && <small className="channel">{channelName(account.channel)}</small>}
                    </button>
                  );
                })}
              </div>
            )}
          </section>
        </>
      )}

      {menu && (
        <div
          className="context"
          style={{ left: menu.x, top: menu.y }}
          role="menu"
          onMouseDown={(event) => event.stopPropagation()}
        >
          <button type="button" onClick={() => { setDetailId(menu.id); setMenu(null); }}>{copy.details}</button>
        </div>
      )}
      {showPermissions && (
        <PermissionCheck copy={copy} onClose={async () => {
          if (store.meta?.setupComplete || await store.completeSetup()) setShowPermissions(false);
        }} />
      )}
      {showAbout && <About copy={copy} version={store.meta?.version ?? ""} onClose={() => setShowAbout(false)} />}
      {accessibilityPrompt && (
        <div className="sheet-backdrop">
          <section className="prompt" role="alertdialog">
            <h2>{copy.allowAccessibility}</h2>
            <p>{copy.accessibilityExplain}</p>
            <div className="row">
              <button type="button" onClick={() => { void invoke("open_accessibility_settings"); setAccessibilityPrompt(false); }}>{copy.openSettings}</button>
              <button type="button" onClick={() => setAccessibilityPrompt(false)}>{copy.later}</button>
            </div>
          </section>
        </div>
      )}
    </main>
  );
}

function SortMenu({ copy, value, onChange }: { copy: ReturnType<typeof useCopy>; value: SortPreference; onChange: (value: SortPreference) => void }) {
  const [open, setOpen] = useState(false);
  const options: { value: SortPreference; label: string }[] = [
    { value: "email", label: copy.sortEmail },
    { value: "frequency", label: copy.sortFrequency },
    { value: "recent", label: copy.sortRecent },
  ];
  const current = options.find((option) => option.value === value)?.label ?? copy.sort;
  return (
    <div className="menu">
      <button type="button" onClick={() => setOpen((state) => !state)}>{copy.sort}: {current}</button>
      {open && (
        <div className="menu-panel" role="menu">
          {options.map((option) => (
            <button key={option.value} type="button" role="menuitem" onClick={() => { onChange(option.value); setOpen(false); }}>{option.label}</button>
          ))}
        </div>
      )}
    </div>
  );
}
