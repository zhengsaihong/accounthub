import type { Account } from '../types';
import { useAccountStore } from '../hooks/useAccountStore';
import { Avatar } from './Avatar';

const accent = '#0D7F72';

function channelLabel(channelId: string): string {
  switch (channelId) {
    case 'stable': return 'Chrome';
    case 'beta':   return 'Chrome Beta';
    case 'dev':    return 'Chrome Dev';
    case 'canary': return 'Chrome Canary';
    default:       return 'Chrome';
  }
}

interface ContextMenu {
  x: number;
  y: number;
  account: Account;
}

export function AccountDetail({
  account,
  onClose,
  onLaunch,
}: {
  account: Account;
  onClose: () => void;
  onLaunch: (id: string, url?: string) => void;
}) {
  const { launchCount, lastLaunch } = useAccountStore();
  const count = launchCount(account.id);
  const last = lastLaunch(account.id);

  return (
    /* Overlay */
    <div
      className="fixed inset-0 z-50 flex items-center justify-center"
      style={{ background: 'rgba(0,0,0,.35)' }}
      onClick={onClose}
    >
      <div
        className="rounded-2xl p-6 w-80 shadow-2xl"
        style={{ background: '#fff' }}
        onClick={e => e.stopPropagation()}
      >
        {/* Header */}
        <div className="flex items-center gap-4 mb-5">
          <Avatar account={account} size="lg" />
          <div className="min-w-0">
            <div className="text-[16px] font-bold truncate" style={{ color: '#111' }}>
              {account.displayName}
            </div>
            {account.email && (
              <div className="text-[13px] truncate mt-0.5" style={{ color: 'rgba(0,0,0,.5)' }}>
                {account.email}
              </div>
            )}
          </div>
        </div>

        {/* Info rows */}
        <div className="space-y-2.5 mb-5">
          <InfoRow label="浏览器" value={channelLabel(account.channel as string)} />
          <InfoRow label="Profile 目录" value={account.profileDirectory} />
          <InfoRow label="启动次数" value={count > 0 ? `${count} 次` : '从未启动'} />
          {last && (
            <InfoRow
              label="上次使用"
              value={last.toLocaleString('zh-CN', { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' })}
            />
          )}
        </div>

        {/* Actions */}
        <div className="flex flex-col gap-2">
          <button
            onClick={() => { onLaunch(account.id); onClose(); }}
            className="w-full py-2 rounded-xl text-[14px] font-semibold text-white transition-colors"
            style={{ background: accent }}
          >
            打开账号
          </button>
          <button
            onClick={() => { onLaunch(account.id, 'https://myaccount.google.com/'); onClose(); }}
            className="w-full py-2 rounded-xl text-[14px] font-medium border transition-colors"
            style={{ borderColor: '#e5e7eb', color: '#444' }}
          >
            打开 Google 账号页面
          </button>
          <button
            onClick={onClose}
            className="w-full py-2 rounded-xl text-[14px] transition-colors"
            style={{ color: 'rgba(0,0,0,.4)' }}
          >
            关闭
          </button>
        </div>
      </div>
    </div>
  );
}

function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex items-start justify-between gap-3">
      <span className="text-[13px] flex-shrink-0" style={{ color: 'rgba(0,0,0,.4)' }}>{label}</span>
      <span className="text-[13px] text-right" style={{ color: '#111' }}>{value}</span>
    </div>
  );
}

export function ContextMenuPopup({
  menu,
  onDetail,
  onDismiss,
}: {
  menu: ContextMenu;
  onDetail: (account: Account) => void;
  onDismiss: () => void;
}) {
  return (
    <>
      <div className="fixed inset-0 z-40" onClick={onDismiss} />
      <div
        className="fixed z-50 py-1 rounded-xl shadow-xl"
        style={{
          left: menu.x,
          top: menu.y,
          background: '#fff',
          border: '1px solid rgba(0,0,0,.1)',
          minWidth: 160,
          boxShadow: '0 8px 24px rgba(0,0,0,.14)',
        }}
      >
        <button
          onClick={() => { onDetail(menu.account); onDismiss(); }}
          className="w-full text-left px-3.5 py-2 text-[13px] hover:bg-gray-50 transition-colors"
          style={{ color: '#111' }}
        >
          查看账号详情
        </button>
      </div>
    </>
  );
}
