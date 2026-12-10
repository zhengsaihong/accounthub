import type { Account } from '../types';

interface AvatarProps {
  account: Account;
  size?: 'sm' | 'md' | 'lg';
}

// Same vivid palette as the original Swift version
const COLORS = [
  '#E74C3C', '#E67E22', '#F1C40F', '#2ECC71',
  '#1ABC9C', '#3498DB', '#9B59B6', '#E91E63',
  '#FF5722', '#00BCD4', '#8BC34A', '#FF9800',
];

function colorFromName(name: string): string {
  const code = [...name].reduce((acc, c) => acc + c.charCodeAt(0), 0);
  return COLORS[code % COLORS.length];
}

export function Avatar({ account, size = 'md' }: AvatarProps) {
  const dim = size === 'sm' ? 30 : size === 'lg' ? 52 : 38;
  const fontSize = size === 'sm' ? 12 : size === 'lg' ? 20 : 15;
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
        background: colorFromName(account.displayName),
      }}
      className="rounded-full flex items-center justify-center text-white font-semibold flex-shrink-0 leading-none"
    >
      {initial}
    </div>
  );
}


