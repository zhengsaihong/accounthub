import type { Account } from '../types';

interface AvatarProps {
  account: Account;
  size?: 'sm' | 'md';
}

// Deterministic soft hue from name — stays in a muted palette
function hueFromName(name: string): string {
  const hues = [215, 160, 275, 30, 340, 185, 50, 0];
  const idx = (name.charCodeAt(0) + (name.charCodeAt(1) || 0)) % hues.length;
  return `hsl(${hues[idx]}, 28%, 56%)`;
}

export function Avatar({ account, size = 'md' }: AvatarProps) {
  const dim = size === 'sm' ? 28 : 34;
  const fontSize = size === 'sm' ? 11 : 13;
  const initial = (account.displayName?.[0] ?? account.email?.[0] ?? '?').toUpperCase();

  if (account.avatarData) {
    return (
      <img
        src={`data:image/jpeg;base64,${account.avatarData}`}
        alt=""
        style={{ width: dim, height: dim }}
        className="rounded-full object-cover flex-shrink-0"
      />
    );
  }

  return (
    <div
      style={{
        width: dim,
        height: dim,
        fontSize,
        backgroundColor: hueFromName(account.displayName),
      }}
      className="rounded-full flex items-center justify-center text-white font-medium flex-shrink-0 leading-none"
    >
      {initial}
    </div>
  );
}

