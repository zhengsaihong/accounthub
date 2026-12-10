import React, { useMemo, useState, useRef, useEffect } from 'react';
import type { Account, SortPreference } from '../types';
import { useAccountStore } from '../hooks/useAccountStore';
import { Avatar } from './Avatar';

// Fuzzy search matching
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
    // Emails first, then alphabetical by displayName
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

  const handleLaunch = (account: Account) => {
    launch(account.id);
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.metaKey || e.ctrlKey) {
      const num = parseInt(e.key);
      if (num >= 1 && num <= 9) {
        const target = matches[num - 1];
        if (target) {
          e.preventDefault();
          launch(target.id);
        }
      }
    }
    if (e.key === 'Enter' && matches.length === 1) {
      launch(matches[0].id);
    }
  };

  return (
    <div className="flex flex-col h-screen p-5 gap-4" onKeyDown={handleKeyDown}>
      {/* Header */}
      <div className="flex items-center gap-3">
        <div className="flex-1">
          <h1 className="text-2xl font-semibold text-gray-900">Accounts</h1>
        </div>
        <SortMenu value={sortPreference} onChange={setSortPreference} />
        <button
          onClick={() => scan(true)}
          disabled={isScanning}
          className="p-2 rounded-lg text-gray-500 hover:bg-gray-100 hover:text-gray-700 transition-colors disabled:opacity-50"
          title="Refresh"
        >
          <svg className={`w-4 h-4 ${isScanning ? 'animate-spin' : ''}`} fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
          </svg>
        </button>
      </div>

      {/* Search bar */}
      <div className="relative">
        <svg className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-gray-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
        </svg>
        <input
          ref={searchRef}
          value={query}
          onChange={e => setQuery(e.target.value)}
          placeholder="Search accounts…"
          className="w-full pl-9 pr-4 py-2 bg-gray-100 rounded-xl text-sm outline-none focus:ring-2 focus:ring-teal-500 focus:bg-white transition-colors"
        />
        {query && (
          <button
            onClick={() => setQuery('')}
            className="absolute right-3 top-1/2 -translate-y-1/2 text-gray-400 hover:text-gray-600"
          >
            ×
          </button>
        )}
      </div>

      {/* Status messages */}
      {statusMessage && (
        <div className="text-sm text-red-600 bg-red-50 px-3 py-2 rounded-lg">
          {statusMessage}
        </div>
      )}
      {failedChannels.length > 0 && (
        <div className="text-sm text-amber-700 bg-amber-50 px-3 py-2 rounded-lg flex items-center justify-between gap-2">
          <span>Could not read some Chrome profiles.</span>
          <button onClick={() => scan(true)} className="font-medium hover:underline">Retry</button>
        </div>
      )}

      {/* Count label */}
      {hasScanned && (
        <div className="text-xs font-semibold text-gray-400 uppercase tracking-wide">
          {query.trim() ? `Results · ${matches.length}` : `All Accounts · ${accounts.length}`}
        </div>
      )}

      {/* Account grid */}
      <div className="flex-1 overflow-y-auto -mx-1 px-1">
        {isScanning && accounts.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-32 text-gray-400 gap-2">
            <svg className="w-6 h-6 animate-spin" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
            </svg>
            <span className="text-sm">Finding Chrome accounts…</span>
          </div>
        ) : matches.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-32 text-gray-400 gap-2">
            <svg className="w-8 h-8" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
            </svg>
            <span className="text-sm">{accounts.length === 0 ? 'No accounts found' : 'No matching accounts'}</span>
          </div>
        ) : (
          <div className="grid grid-cols-[repeat(auto-fill,minmax(160px,1fr))] gap-3">
            {matches.map((account, idx) => (
              <AccountCard
                key={account.id}
                account={account}
                shortcutNum={idx < 9 ? idx + 1 : undefined}
                onLaunch={() => handleLaunch(account)}
                launchCount={launchCount(account.id)}
              />
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

function AccountCard({
  account, shortcutNum, onLaunch, launchCount
}: {
  account: Account;
  shortcutNum?: number;
  onLaunch: () => void;
  launchCount: number;
}) {
  return (
    <button
      onClick={onLaunch}
      className="card-hover p-3.5 text-left w-full relative group"
    >
      {shortcutNum && (
        <span className="absolute top-2 right-2 text-[10px] text-gray-300 group-hover:text-gray-400 font-mono">
          ⌘{shortcutNum}
        </span>
      )}
      <div className="flex items-start justify-between mb-3">
        <Avatar account={account} size="md" />
        <svg className="w-3.5 h-3.5 text-gray-300 group-hover:text-teal-600 transition-colors mt-1" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
        </svg>
      </div>
      <div>
        <div className="text-sm font-semibold text-gray-900 truncate leading-tight">
          {account.displayName}
        </div>
        {account.email && account.email !== account.displayName && (
          <div className="text-[11px] text-gray-500 truncate mt-0.5">{account.email}</div>
        )}
        {launchCount > 0 && (
          <div className="text-[10px] text-gray-400 mt-1">{launchCount}× launched</div>
        )}
      </div>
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
        className="p-2 rounded-lg text-gray-500 hover:bg-gray-100 hover:text-gray-700 transition-colors"
        title="Sort"
      >
        <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M3 4h13M3 8h9m-9 4h6m4 0l4-4m0 0l4 4m-4-4v12" />
        </svg>
      </button>
      {open && (
        <div className="absolute right-0 top-9 z-50 bg-white border border-gray-200 rounded-xl shadow-lg py-1 min-w-36">
          {options.map(opt => (
            <button
              key={opt.value}
              onClick={() => { onChange(opt.value); setOpen(false); }}
              className={`w-full text-left px-3 py-2 text-sm hover:bg-gray-50 transition-colors flex items-center gap-2 ${value === opt.value ? 'text-teal-700 font-medium' : 'text-gray-700'}`}
            >
              {value === opt.value && <span className="w-1.5 h-1.5 rounded-full bg-teal-600" />}
              {value !== opt.value && <span className="w-1.5 h-1.5" />}
              {opt.label}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
