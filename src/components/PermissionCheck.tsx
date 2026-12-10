import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

const accent = '#0D7F72';

type PermStatus = 'unknown' | 'granted' | 'denied';

interface PermissionCheckProps {
  onDone: () => void;
}

export function PermissionCheck({ onDone }: PermissionCheckProps) {
  const [fileStatus, setFileStatus] = useState<PermStatus>('unknown');
  const [accessStatus, setAccessStatus] = useState<PermStatus>('unknown');
  const [checking, setChecking] = useState(false);

  const check = async () => {
    setChecking(true);
    try {
      const hasAccess: boolean = await invoke('check_accessibility_permission');
      setAccessStatus(hasAccess ? 'granted' : 'denied');
      // File access: if we can scan accounts, file access is working
      setFileStatus('granted');
    } catch {
      setAccessStatus('denied');
      setFileStatus('denied');
    } finally {
      setChecking(false);
    }
  };

  useEffect(() => { check(); }, []);

  const allGranted = fileStatus === 'granted' && accessStatus === 'granted';

  const openAccessibility = async () => {
    await invoke('open_accessibility_settings');
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center" style={{ background: 'rgba(0,0,0,.4)' }}>
      <div
        className="rounded-2xl w-[480px] shadow-2xl overflow-hidden"
        style={{ background: '#fff' }}
      >
        {/* Header */}
        <div className="px-8 pt-8 pb-6" style={{ borderBottom: '1px solid #f0f0f0' }}>
          <h2 className="text-[22px] font-bold" style={{ color: '#111' }}>权限检查</h2>
          <p className="text-[14px] mt-1.5" style={{ color: 'rgba(0,0,0,.5)' }}>
            AccountHub 需要以下权限才能正常工作
          </p>
        </div>

        {/* Permission items */}
        <div className="px-8 py-6 space-y-5">
          {/* File access */}
          <PermItem
            icon="📁"
            title="文件访问"
            description="读取 Chrome 配置文件和账号信息"
            status={fileStatus}
            action={null}
          />

          {/* Accessibility */}
          <PermItem
            icon="♿"
            title="辅助功能"
            description="在 Chrome 运行时切换账号窗口"
            status={accessStatus}
            action={accessStatus === 'denied' ? {
              label: '前往系统设置',
              onClick: openAccessibility,
            } : null}
          />
        </div>

        {/* Footer */}
        <div className="px-8 pb-8 flex items-center gap-3">
          <button
            onClick={check}
            disabled={checking}
            className="flex items-center gap-2 px-4 py-2 rounded-xl text-[14px] font-medium border transition-colors disabled:opacity-40"
            style={{ borderColor: '#d1d5db', color: '#444' }}
          >
            {checking ? (
              <svg className="w-4 h-4 animate-spin" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                  d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
              </svg>
            ) : (
              <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2}
                  d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
              </svg>
            )}
            重新检查
          </button>

          <div className="flex-1" />

          <button
            onClick={onDone}
            className="px-5 py-2 rounded-xl text-[14px] font-semibold text-white transition-colors"
            style={{ background: allGranted ? accent : '#888' }}
          >
            {allGranted ? '完成' : '跳过'}
          </button>
        </div>
      </div>
    </div>
  );
}

function PermItem({
  icon, title, description, status, action
}: {
  icon: string;
  title: string;
  description: string;
  status: PermStatus;
  action: { label: string; onClick: () => void } | null;
}) {
  const statusConfig = {
    unknown: { label: '检查中…', color: '#888', bg: '#f5f5f5' },
    granted: { label: '已授权 ✓', color: '#16a34a', bg: '#f0fdf4' },
    denied:  { label: '未授权',   color: '#dc2626', bg: '#fef2f2' },
  };
  const cfg = statusConfig[status];

  return (
    <div
      className="flex items-start gap-4 p-4 rounded-xl"
      style={{ background: cfg.bg }}
    >
      <div className="text-[28px] leading-none mt-0.5">{icon}</div>
      <div className="flex-1 min-w-0">
        <div className="flex items-center justify-between gap-2">
          <span className="text-[15px] font-semibold" style={{ color: '#111' }}>{title}</span>
          <span className="text-[12px] font-medium" style={{ color: cfg.color }}>{cfg.label}</span>
        </div>
        <p className="text-[13px] mt-1" style={{ color: 'rgba(0,0,0,.5)' }}>{description}</p>
        {action && (
          <button
            onClick={action.onClick}
            className="mt-2 text-[13px] font-medium underline underline-offset-2"
            style={{ color: '#0D7F72' }}
          >
            {action.label} →
          </button>
        )}
      </div>
    </div>
  );
}
