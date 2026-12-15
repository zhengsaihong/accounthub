import type { Account } from "../types";

export function Avatar({ account, size }: { account: Account; size: number }) {
  if (account.avatarData) {
    return <img className="avatar" src={`data:image/png;base64,${account.avatarData}`} alt="" width={size} height={size} />;
  }
  return (
    <span className="avatar fallback" style={{ width: size, height: size }} aria-hidden="true">
      <svg viewBox="0 0 24 24" width={size * 0.62} height={size * 0.62}>
        <path fill="currentColor" d="M12 12a4 4 0 1 0-4-4 4 4 0 0 0 4 4zm0 2c-3.3 0-8 1.7-8 5v1h16v-1c0-3.3-4.7-5-8-5z" />
      </svg>
    </span>
  );
}
