import React, { useMemo, useState, useRef, useEffect } from 'react';
import type { Account, SortPreference } from '../types';
import { useAccountStore } from '../hooks/useAccountStore';
import { Avatar } from './Avatar';

function fuzzyMatch(query: string, text: string): boolean {
  if (!query) return true;
  const q = query.toLowerCase();
  const t = text.toLowerCase();
  if (t.includes(q)) return true;
  let qi = 0;
  for (const c of t) {
    if (c === q[qi]) qi++;
    if (qi === q.length) return true;
  }
  return false;
}

function sortAccounts(
  accounts: Account[],
  pref: SortPreference,
  launchCount: (id: string) => number,
  lastLaunch: (id: string) => Date | null
): Account[] {
  const sorted = [...accounts];
  if (pref === 'Email') {
    sorted.sort((a, b) => {
      if (a.email && !b.email) return -1;
      if (!a.email && b.email) return 1;
      return (a.email ?? a.displayName).localeCompare(b.email ?? b.displayName);
    });
  } else if (pref === 'Frequency') {
    sorted.sort((a, b) => {
      const diff = launchCount(b.id) - launchCount(a.id);
      if (diff !== 0) return diff;
      return (a.email ?? a.displayName).localeCompare(b.email ?? b.displayName);
    });
  } else if (pref === 'Recent') {
    sorted.sort((a, b) => {
      const aDate = lastLaunch(a.id);
      const bDate = lastLaunch(b.id);
      if (bDate && aDate) return bDate.getTime() - aDate.getTime();
      if (bDate) return 1;
      if (aDate) return -1;
      return (a.email ?? a.displayName).localeCompare(b.email ?? b.displayName);
    });
  }
  return sorted;
}

export function AccountList() {
  const {
    accounts, failedChannels, isScanning, hasScanned,
    sortPreference, statusMessage, scan, launch,
    setSortPreference, launchCount, lastLaunch,
  } = useAccountStore();

  const [query, setQuery] = useState('');
  const searchRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    scan();
    searchRef.current?.focus();
  }, []);

  const sortedAccounts = useMemo(
    () => sortAccounts(accounts, sortPreference, launchCount, lastLaunch),
    [accounts, sortPreference, launchCount, lastLaunch]
  );

  const matches = useMemo(() => {
    if (!query.trim()) return sortedAccounts;
    return sortedAccounts.filter(a => fuzzyMatch(query.trim(), a.searchText));
  }, [sortedAccounts, query]);

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.metaKey || e.ctrlKey) {
      const num = parseInt(e.key);
      if (num >= 1 && num <= 9) {
        const target = matches[num - 1];
        if (target) { e.preventDefault(); launch(target.id); }
      }
    }
    if (e.key === 'Enter' && matches.length === 1) launch(matches[0].id);
  };

  return (
    <div
      className="flex flex-col h-full"
      style={{ background: '#F9F9F9' }}
      onKeyDown={handleKeyDown}
    >
      {/* Top bar */}
      <div
        className="flex items-center gap-2 px-4 pt-4 pb-3"
        style={{ borderBottom: '1px solid rgba(0,0,0,.07)' }}
      >
        {/* Search */}
        <div className="relative flex-1">
          <svg
            className="absolute left-2.5 top-1/2 -translate-y-1/2 w-3.5 h-3.5"
            style={{ color: 'rgba(0,0,0,.3)' }}
            fill="none" viewBox="0 0 24 24" stroke="currentColor"
          >
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
              d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
          </svg>
          <input
            ref={searchRef}
            value={query}
            onChange={e => setQuery(e.target.value)}
            placeholder="Search"
            className="w-full pl-8 pr-7 py-1.5 rounded-lg text-[13px] outline-none transition-colors"
            style={{
              background: 'rgba(0,0,0,.06)',
              color: '#111',
            }}
          />
          {query && (
            <button
              onClick={() => setQuery('')}
              className="absolute right-2.5 top-1/2 -translate-y-1/2 w-3.5 h-3.5 rounded-full flex items-center justify-center text-[10px]"
              style={{ background: 'rgba(0,0,0,.2)', color: '#fff' }}
            >
              ×
            </button>
          )}
        </div>

        {/* Sort button */}
        <SortMenu value={sortPreference} onChange={setSortPreference} />

        {/* Refresh button */}
        <button
          onClick={() => scan(true)}
          disabled={isScanning}
          className="w-7 h-7 flex items-center justify-center rounded-lg transition-colors disabled:opacity-40"
          style={{ color: 'rgba(0,0,0,.35)' }}
          title="Refresh"
        >
          <svg className={`w-3.5 h-3.5 ${isScanning ? 'animate-spin' : ''}`}
            fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
              d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
          </svg>
        </button>
      </div>

      {/* Inline notices */}
      {(statusMessage || failedChannels.length > 0) && (
        <div className="px-4 py-2" style={{ borderBottom: '1px solid rgba(0,0,0,.06)' }}>
          {statusMessage && (
            <p className="text-[12px]" style={{ color: '#c0392b' }}>{statusMessage}</p>
          )}
          {failedChannels.length > 0 && (
            <p className="text-[12px] flex items-center gap-2" style={{ color: '#7a6000' }}>
              <span>Could not read some Chrome profiles.</span>
              <button
                onClick={() => scan(true)}
                className="underline underline-offset-2"
              >Retry</button>
            </p>
          )}
        </div>
      )}

      {/* Count row */}
      {hasScanned && (
        <div
          className="px-4 py-1.5 flex items-center justify-between"
          style={{ borderBottom: '1px solid rgba(0,0,0,.06)' }}
        >
          <span
            className="text-[11px] font-medium tracking-wide"
            style={{ color: 'rgba(0,0,0,.35)' }}
          >
            {query.trim()
              ? `${matches.length} result${matches.length !== 1 ? 's' : ''}`
              : `${accounts.length} accounts`}
          </span>
        </div>
      )}

      {/* Account list */}
      <div className="flex-1 overflow-y-auto">
        {isScanning && accounts.length === 0 ? (
          <div className="flex items-center justify-center h-24 gap-2" style={{ color: 'rgba(0,0,0,.3)' }}>
            <svg className="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
            </svg>
            <span className="text-[13px]">Scanning Chrome profiles…</span>
          </div>
        ) : matches.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-24 gap-1" style={{ color: 'rgba(0,0,0,.3)' }}>
            <span className="text-[13px]">
              {accounts.length === 0 ? 'No Chrome accounts found' : 'No results'}
            </span>
          </div>
        ) : (
          <div>
            {matches.map((account, idx) => (
              <AccountRow
                key={account.id}
                account={account}
                shortcutNum={idx < 9 ? idx + 1 : undefined}
                onLaunch={() => launch(account.id)}
                launchCount={launchCount(account.id)}
              />
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

function AccountRow({
  account, shortcutNum, onLaunch, launchCount
}: {
  account: Account;
  shortcutNum?: number;
  onLaunch: () => void;
  launchCount: number;
}) {
  const [hovered, setHovered] = useState(false);

  return (
    <button
      onClick={onLaunch}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      className="w-full text-left flex items-center gap-3 px-4 py-2 transition-colors"
      style={{
        background: hovered ? 'rgba(0,0,0,.04)' : 'transparent',
        borderBottom: '1px solid rgba(0,0,0,.04)',
      }}
    >
      <Avatar account={account} size="md" />

      <div className="flex-1 min-w-0">
        <div
          className="text-[13px] font-medium truncate leading-snug"
          style={{ color: '#111' }}
        >
          {account.displayName}
        </div>
        {account.email && account.email !== account.displayName && (
          <div
            className="text-[11.5px] truncate leading-snug"
            style={{ color: 'rgba(0,0,0,.4)' }}
          >
            {account.email}
          </div>
        )}
      </div>

      {launchCount > 0 && (
        <span
          className="text-[11px] tabular-nums flex-shrink-0"
          style={{ color: 'rgba(0,0,0,.25)' }}
        >
          {launchCount}×
        </span>
      )}

      {shortcutNum && (
        <span
          className="text-[11px] flex-shrink-0 font-mono"
          style={{ color: 'rgba(0,0,0,.2)', minWidth: 20, textAlign: 'right' }}
        >
          ⌘{shortcutNum}
        </span>
      )}
    </button>
  );
}

function SortMenu({
  value,
  onChange,
}: {
  value: SortPreference;
  onChange: (v: SortPreference) => void;
}) {
  const [open, setOpen] = useState(false);
  const options: { value: SortPreference; label: string }[] = [
    { value: 'Email', label: 'Email' },
    { value: 'Frequency', label: 'Most Used' },
    { value: 'Recent', label: 'Recently Used' },
  ];

  return (
    <div className="relative">
      <button
        onClick={() => setOpen(o => !o)}
        className="w-7 h-7 flex items-center justify-center rounded-lg transition-colors"
        style={{ color: open ? '#111' : 'rgba(0,0,0,.35)' }}
        title="Sort"
      >
        <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
            d="M3 4h13M3 8h9m-9 4h6m4 0l4-4m0 0l4 4m-4-4v12" />
        </svg>
      </button>

      {open && (
        <>
          <div
            className="fixed inset-0 z-40"
            onClick={() => setOpen(false)}
          />
          <div
            className="absolute right-0 top-8 z-50 py-1 rounded-xl shadow-xl"
            style={{
              background: '#fff',
              border: '1px solid rgba(0,0,0,.1)',
              minWidth: 148,
              boxShadow: '0 8px 24px rgba(0,0,0,.12)',
            }}
          >
            {options.map(opt => (
              <button
                key={opt.value}
                onClick={() => { onChange(opt.value); setOpen(false); }}
                className="w-full text-left px-3 py-1.5 text-[13px] flex items-center gap-2 transition-colors hover:bg-gray-50"
                style={{ color: value === opt.value ? '#1a7a6a' : '#333', fontWeight: value === opt.value ? 500 : 400 }}
              >
                <span
                  className="w-1.5 h-1.5 rounded-full flex-shrink-0"
                  style={{ background: value === opt.value ? '#1a7a6a' : 'transparent' }}
                />
                {opt.label}
              </button>
            ))}
          </div>
        </>
      )}
    </div>
  );
}

