import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

const accent = '#0D7F72';

type PermStatus = 'unknown' | 'granted' | 'denied';

export function PermissionCheck({ onDone }: { onDone: () => void }) {
  const [accessStatus, setAccessStatus] = useState<PermStatus>('unknown');
  const [checking, setChecking] = useState(false);

  const check = async () => {
    setChecking(true);
    try {
      const hasAccess: boolean = await invoke('check_accessibility_permission');
      setAccessStatus(hasAccess ? 'granted' : 'denied');
    } catch {
      setAccessStatus('denied');
    } finally {
      setChecking(false);
    }
  };

  useEffect(() => { check(); }, []);

  const openAccessibility = async () => {
    await invoke('open_accessibility_settings');
  };

  const allOk = accessStatus === 'granted';

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center"
      style={{ background: 'rgba(0,0,0,.45)', backdropFilter: 'blur(4px)' }}
    >
      <div className="rounded-2xl w-[440px] overflow-hidden" style={{ background: '#fff', boxShadow: '0 24px 64px rgba(0,0,0,.2)' }}>

        {/* Header */}
        <div className="px-7 pt-7 pb-5">
          <h2 className="text-[20px] font-bold" style={{ color: '#111' }}>所需权限</h2>
          <p className="text-[13px] mt-1" style={{ color: 'rgba(0,0,0,.45)' }}>
            AccountHub 需要以下权限才能正常工作
          </p>
        </div>

        {/* Permission items */}
        <div className="px-7 pb-7 space-y-3">
          {/* File access — always OK since we read directly */}
          <PermRow
            title="文件访问"
            desc="读取 Chrome 配置文件和账号信息"
            status="granted"
            onAction={null}
          />

          {/* Accessibility */}
          <PermRow
            title="辅助功能"
            desc="在 Chrome 运行时切换账号窗口"
            status={accessStatus}
            onAction={accessStatus !== 'granted' ? { label: '前往系统设置', fn: openAccessibility } : null}
            loading={checking && accessStatus === 'unknown'}
          />
        </div>

        {/* Footer */}
        <div
          className="px-7 py-5 flex items-center gap-3"
          style={{ borderTop: '1px solid #f0f0f0' }}
        >
          <button
            onClick={check}
            disabled={checking}
            className="flex items-center gap-1.5 text-[13px] font-medium transition-opacity disabled:opacity-40"
            style={{ color: 'rgba(0,0,0,.45)' }}
          >
            <svg className={`w-3.5 h-3.5 ${checking ? 'animate-spin' : ''}`} fill="none" viewBox="0 0 24 24" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
            </svg>
            重新检查
          </button>
          <div className="flex-1" />
          <button
            onClick={onDone}
            className="px-5 py-2 rounded-xl text-[14px] font-semibold text-white"
            style={{ background: accent }}
          >
            {allOk ? '完成' : '跳过'}
          </button>
        </div>
      </div>
    </div>
  );
}

function PermRow({
  title, desc, status, onAction, loading
}: {
  title: string;
  desc: string;
  status: PermStatus;
  onAction: { label: string; fn: () => void } | null;
  loading?: boolean;
}) {
  const badge = status === 'granted'
    ? { text: '已授权', color: '#16a34a' }
    : status === 'denied'
    ? { text: '未授权', color: '#dc2626' }
    : { text: '检查中', color: '#888' };

  return (
    <div
      className="flex items-center gap-4 px-4 py-3.5 rounded-xl"
      style={{ border: '1.5px solid', borderColor: status === 'granted' ? '#d1fae5' : status === 'denied' ? '#fee2e2' : '#f0f0f0' }}
    >
      {/* Status dot */}
      <div
        className="w-2.5 h-2.5 rounded-full flex-shrink-0"
        style={{ background: loading ? '#ccc' : badge.color, opacity: loading ? 0.5 : 1 }}
      />

      {/* Text */}
      <div className="flex-1 min-w-0">
        <div className="text-[14px] font-semibold" style={{ color: '#111' }}>{title}</div>
        <div className="text-[12px] mt-0.5" style={{ color: 'rgba(0,0,0,.45)' }}>{desc}</div>
        {onAction && (
          <button
            onClick={onAction.fn}
            className="text-[12px] font-medium mt-1.5 underline underline-offset-2"
            style={{ color: accent }}
          >
            {onAction.label} →
          </button>
        )}
      </div>

      {/* Badge */}
      <span className="text-[12px] font-medium flex-shrink-0" style={{ color: badge.color }}>
        {loading ? '…' : badge.text}
      </span>
    </div>
  );
}
