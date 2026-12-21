import { useState } from "react";
import { channelName, type Copy } from "../i18n";
import { useAccountStore } from "../hooks/useAccountStore";
import type { Account } from "../types";
import { Avatar } from "./Avatar";

export function AccountDetail({
  account,
  copy,
  status,
  onBack,
  onLaunch,
}: {
  account: Account;
  copy: Copy;
  status: string;
  onBack: () => void;
  onLaunch: (account: Account, url?: string) => void;
}) {
  const launchCount = useAccountStore((state) => state.usage.launchCounts[account.id] ?? 0);
  const lastLaunched = useAccountStore((state) => state.usage.lastLaunched[account.id]);
  const check = useAccountStore((state) => state.checks[checkKey(account)]);
  const failed = useAccountStore((state) => state.scanFailed || state.failedChannels.includes(account.channel));
  const ready = useAccountStore((state) => state.readyChannels.includes(account.channel));
  const unavailable = useAccountStore((state) => state.unavailableWindowChannels.includes(account.channel));
  const open = useAccountStore((state) => state.openAccountIds.includes(account.id));
  const recordCheck = useAccountStore((state) => state.recordCheck);
  const scan = useAccountStore((state) => state.scan);
  const [menuOpen, setMenuOpen] = useState(false);

  const windowLabel = unavailable || !ready ? copy.statusUnavailable : open ? copy.statusOpen : copy.statusClosed;
  const checkLabel = check?.result === "usable" ? copy.usable : check?.result === "signInRequired" ? copy.signIn : check?.result === "verificationRequired" ? copy.verification : copy.notChecked;

  return (
    <section className="detail">
      <button className="text-button" type="button" onClick={onBack}>{copy.back}</button>
      <div className="identity">
        <Avatar account={account} size={42} />
        <div>
          <strong>{account.displayName}</strong>
          {account.email && <p className="muted selectable">{account.email}</p>}
        </div>
      </div>
      <dl>
        <Row label={copy.profile} value={account.localName} />
        <Row label={copy.browser} value={channelName(account.channel)} />
        <Row label={copy.windowStatus} value={windowLabel} />
        <Row label={copy.launchCount} value={copy.launchCountValue(launchCount)} />
        {lastLaunched && <Row label={copy.lastOpened} value={formatDate(lastLaunched)} />}
      </dl>
      <hr />
      <dl>
        <Row label={copy.recorded} value={checkLabel} />
        {check && <Row label={copy.lastChecked} value={formatDate(check.date)} />}
      </dl>
      {failed ? (
        <div className="notice">
          <p>{copy.refreshFailedDetail}</p>
          <button type="button" onClick={() => void scan()}>{copy.retry}</button>
        </div>
      ) : status && <p className="muted">{status}</p>}
      <button className="primary" type="button" disabled={!ready} onClick={() => onLaunch(account, "https://myaccount.google.com/")}>{copy.openGoogle}</button>
      <div className="menu">
        <button type="button" disabled={!ready} onClick={() => setMenuOpen((open) => !open)}>{copy.recordCheck}</button>
        {menuOpen && ready && (
          <div className="menu-panel" role="menu">
            {(["usable", "signInRequired", "verificationRequired"] as const).map((result) => (
              <button key={result} type="button" role="menuitem" onClick={() => { void recordCheck(checkKey(account), result); setMenuOpen(false); }}>
                {result === "usable" ? copy.usable : result === "signInRequired" ? copy.signIn : copy.verification}
              </button>
            ))}
          </div>
        )}
      </div>
    </section>
  );
}

function Row({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <dt>{label}</dt>
      <dd>{value}</dd>
    </div>
  );
}

function checkKey(account: Account): string {
  return account.id;
}

function formatDate(millis: number): string {
  return new Date(millis).toLocaleString([], { year: "numeric", month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" });
}
