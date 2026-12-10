import type { Account } from '../types';

interface AvatarProps {
  account: Account;
  size?: 'sm' | 'md' | 'lg';
}

const sizeClasses = {
  sm: 'w-8 h-8 text-sm',
  md: 'w-10 h-10 text-base',
  lg: 'w-14 h-14 text-xl',
};

// Generate a consistent color for a name
function colorFromName(name: string): string {
  const colors = [
    'bg-blue-500', 'bg-green-500', 'bg-purple-500', 'bg-orange-500',
    'bg-pink-500', 'bg-teal-500', 'bg-indigo-500', 'bg-red-500',
  ];
  const idx = name.charCodeAt(0) % colors.length;
  return colors[idx];
}

export function Avatar({ account, size = 'md' }: AvatarProps) {
  const cls = sizeClasses[size];
  const initial = account.displayName?.[0]?.toUpperCase() ?? '?';

  if (account.avatarData) {
    return (
      <img
        src={`data:image/jpeg;base64,${account.avatarData}`}
        alt={account.displayName}
        className={`${cls} rounded-full object-cover flex-shrink-0`}
      />
    );
  }

  return (
    <div
      className={`${cls} ${colorFromName(account.displayName)} rounded-full flex items-center justify-center text-white font-semibold flex-shrink-0`}
    >
      {initial}
    </div>
  );
}
