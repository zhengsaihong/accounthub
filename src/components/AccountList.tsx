import React, { useMemo, useState, useRef, useEffect } from 'react';
import type { Account, SortPreference } from '../types';
import { useAccountStore } from '../hooks/useAccountStore';
import { Avatar } from './Avatar';
import { AccountDetail, ContextMenuPopup } from './AccountDetail';
import { PermissionCheck } from './PermissionCheck';

interface ContextMenu { x: number; y: number; account: Account; }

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

// Channel display name (short)
function channelLabel(channelId: string): string {
  switch (channelId) {
    case 'stable': return 'Chrome';
    case 'beta':   return 'Chrome Beta';
    case 'dev':    return 'Chrome Dev';
    case 'canary': return 'Chrome Canary';
    default:       return 'Chrome';
  }
}

export function AccountList() {
  const {
    accounts, failedChannels, isScanning, hasScanned,
    sortPreference, statusMessage, scan, launch,
    setSortPreference, launchCount, lastLaunch,
  } = useAccountStore();

  const [query, setQuery] = useState('');
  const searchRef = useRef<HTMLInputElement>(null);
  const [searchFocused, setSearchFocused] = useState(false);
  const [contextMenu, setContextMenu] = useState<ContextMenu | null>(null);
  const [detailAccount, setDetailAccount] = useState<Account | null>(null);
  const [showPermissions, setShowPermissions] = useState(false);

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

  // Accent color matching the original teal
  const accent = '#0D7F72';

  return (
    <div className="flex flex-col h-full bg-white" onKeyDown={handleKeyDown}>

      {/* Header */}
      <div className="flex items-start justify-between px-6 pt-7 pb-0">
        <h1
          className="text-[32px] font-bold leading-tight tracking-tight"
          style={{ color: '#111', letterSpacing: '-0.3px' }}
        >
          Google 账号
        </h1>
        <div className="flex items-center gap-2 mt-1.5">
          <SortMenu value={sortPreference} onChange={setSortPreference} accent={accent} />
          <button
            onClick={() => setShowPermissions(true)}
            className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[13px] font-medium border transition-colors"
            style={{ borderColor: '#d1d5db', color: '#444', background: '#fafafa' }}
          >
            <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" />
            </svg>
            权限
          </button>
          <button
            onClick={() => scan(true)}
            disabled={isScanning}
            className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[13px] font-medium border transition-colors disabled:opacity-40"
            style={{ borderColor: '#d1d5db', color: '#444', background: '#fafafa' }}
            title="Refresh"
          >
            <svg className={`w-3.5 h-3.5 ${isScanning ? 'animate-spin' : ''}`}
              fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
            </svg>
            刷新
          </button>
        </div>
      </div>

      {/* Search bar — big, with teal focus ring like original */}
      <div className="px-6 pt-5 pb-3">
        <div
          className="flex items-center gap-3 px-4 py-3 rounded-xl transition-all"
          style={{
            border: `1.5px solid ${searchFocused ? accent : '#d1d5db'}`,
            boxShadow: searchFocused ? `0 0 0 3px ${accent}22` : 'none',
            background: '#fff',
          }}
        >
          <svg className="w-4 h-4 flex-shrink-0" style={{ color: searchFocused ? accent : '#9ca3af' }}
            fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
              d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
          </svg>
          <input
            ref={searchRef}
            value={query}
            onChange={e => setQuery(e.target.value)}
            onFocus={() => setSearchFocused(true)}
            onBlur={() => setSearchFocused(false)}
            placeholder="搜索邮箱或名称"
            className="flex-1 text-[15px] outline-none bg-transparent"
            style={{ color: '#111' }}
          />
          {query && (
            <button
              onClick={() => { setQuery(''); searchRef.current?.focus(); }}
              className="w-5 h-5 rounded-full flex items-center justify-center text-[12px] flex-shrink-0"
              style={{ background: 'rgba(0,0,0,.18)', color: '#fff' }}
            >×</button>
          )}
        </div>
      </div>

      {/* Notices */}
      {(statusMessage || failedChannels.length > 0) && (
        <div className="px-6 pb-2">
          {statusMessage && (
            <p className="text-[13px] text-red-600">{statusMessage}</p>
          )}
          {failedChannels.length > 0 && (
            <div className="flex items-center gap-2 text-[13px]" style={{ color: '#7a6000' }}>
              <span>无法读取部分 Chrome 账号。</span>
              <button onClick={() => scan(true)} className="underline underline-offset-2">重试</button>
            </div>
          )}
        </div>
      )}

      {/* Count row */}
      {hasScanned && (
        <div className="px-6 pb-3 flex items-center justify-between">
          <span className="text-[13px]" style={{ color: 'rgba(0,0,0,.45)' }}>
            {query.trim()
              ? `搜索结果 · ${matches.length}`
              : `全部账号 · ${accounts.length}`}
          </span>
          <span className="text-[12px]" style={{ color: 'rgba(0,0,0,.35)' }}>
            右键点击账号查看详情
          </span>
        </div>
      )}

      {/* Card grid */}
      <div className="flex-1 overflow-y-auto px-5 pb-5">
        {isScanning && accounts.length === 0 ? (
          <div className="flex items-center justify-center gap-2 h-32" style={{ color: 'rgba(0,0,0,.35)' }}>
            <svg className="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
            </svg>
            <span className="text-[14px]">正在扫描 Chrome 账号…</span>
          </div>
        ) : matches.length === 0 ? (
          <div className="flex flex-col items-center justify-center h-32 gap-1" style={{ color: 'rgba(0,0,0,.35)' }}>
            <svg className="w-8 h-8 mb-1" fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5}
                d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
            </svg>
            <span className="text-[14px]">
              {accounts.length === 0 ? '未找到账号' : '没有匹配的账号'}
            </span>
          </div>
        ) : (
          <div
            className="grid gap-3"
            style={{ gridTemplateColumns: 'repeat(auto-fill, minmax(220px, 1fr))' }}
          >
            {matches.map((account, idx) => (
              <AccountCard
                key={account.id}
                account={account}
                shortcutNum={idx < 9 ? idx + 1 : undefined}
                onLaunch={() => launch(account.id)}
                onContextMenu={(x, y) => setContextMenu({ x, y, account })}
                accent={accent}
              />
            ))}
          </div>
        )}
      </div>

      {/* Permission check */}
      {showPermissions && (
        <PermissionCheck onDone={() => { setShowPermissions(false); scan(true); }} />
      )}

      {/* Context menu */}
      {contextMenu && (
        <ContextMenuPopup
          menu={contextMenu}
          onDetail={(acc) => setDetailAccount(acc)}
          onDismiss={() => setContextMenu(null)}
        />
      )}

      {/* Detail panel */}
      {detailAccount && (
        <AccountDetail
          account={detailAccount}
          onClose={() => setDetailAccount(null)}
          onLaunch={(id, url) => launch(id, url)}
        />
      )}
    </div>
  );
}

function AccountCard({
  account, shortcutNum, onLaunch, onContextMenu, accent
}: {
  account: Account;
  shortcutNum?: number;
  onLaunch: () => void;
  onContextMenu: (x: number, y: number) => void;
  accent: string;
}) {
  const [hovered, setHovered] = useState(false);

  const handleContextMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    onContextMenu(e.clientX, e.clientY);
  };

  return (
    <button
      onClick={onLaunch}
      onContextMenu={handleContextMenu}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      className="text-left rounded-2xl p-4 w-full transition-colors"
      style={{
        background: hovered ? '#f5f5f5' : '#fff',
        border: '1.5px solid',
        borderColor: hovered ? '#c8c8c8' : '#e5e7eb',
      }}
    >
      {/* Top: avatar + open label */}
      <div className="flex items-start justify-between mb-3">
        <Avatar account={account} size="lg" />
        <span
          className="flex items-center gap-1 text-[12px] font-medium px-2 py-1 rounded-lg"
          style={{
            color: accent,
            background: `${accent}14`,
          }}
        >
          <svg className="w-3 h-3" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
              d="M7 17L17 7M17 7H7M17 7v10" />
          </svg>
          打开
        </span>
      </div>

      {/* Account info */}
      <div className="min-w-0">
        <div className="text-[15px] font-bold truncate" style={{ color: '#111' }}>
          {account.displayName}
        </div>
        {account.email && account.email !== account.displayName && (
          <div className="text-[13px] truncate mt-0.5" style={{ color: 'rgba(0,0,0,.5)' }}>
            {account.email}
          </div>
        )}
        <div className="text-[12px] mt-1" style={{ color: 'rgba(0,0,0,.38)' }}>
          {channelLabel(account.channel as string)}
        </div>
      </div>

      {shortcutNum && (
        <div
          className="absolute bottom-3 right-3 text-[10px] font-mono"
          style={{ color: 'rgba(0,0,0,.2)' }}
        >
          ⌘{shortcutNum}
        </div>
      )}
    </button>
  );
}

function SortMenu({
  value, onChange, accent
}: {
  value: SortPreference;
  onChange: (v: SortPreference) => void;
  accent: string;
}) {
  const [open, setOpen] = useState(false);
  const options: { value: SortPreference; label: string }[] = [
    { value: 'Email', label: '邮箱' },
    { value: 'Frequency', label: '最常用' },
    { value: 'Recent', label: '最近使用' },
  ];
  const current = options.find(o => o.value === value);

  return (
    <div className="relative">
      <button
        onClick={() => setOpen(o => !o)}
        className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[13px] font-medium border transition-colors"
        style={{ borderColor: '#d1d5db', color: '#444', background: '#fafafa' }}
      >
        <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
            d="M3 4h13M3 8h9m-9 4h6m4 0l4-4m0 0l4 4m-4-4v12" />
        </svg>
        {current?.label}
      </button>
      {open && (
        <>
          <div className="fixed inset-0 z-40" onClick={() => setOpen(false)} />
          <div
            className="absolute right-0 top-9 z-50 py-1.5 rounded-xl"
            style={{
              background: '#fff',
              border: '1px solid rgba(0,0,0,.1)',
              minWidth: 136,
              boxShadow: '0 8px 24px rgba(0,0,0,.12)',
            }}
          >
            {options.map(opt => (
              <button
                key={opt.value}
                onClick={() => { onChange(opt.value); setOpen(false); }}
                className="w-full text-left px-3 py-1.5 text-[13px] flex items-center gap-2 hover:bg-gray-50 transition-colors"
                style={{
                  color: value === opt.value ? accent : '#333',
                  fontWeight: value === opt.value ? 600 : 400,
                }}
              >
                <span
                  className="w-1.5 h-1.5 rounded-full flex-shrink-0 transition-colors"
                  style={{ background: value === opt.value ? accent : 'transparent' }}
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
