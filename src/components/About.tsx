import type { Copy } from "../i18n";

export function About({ copy, version, onClose }: { copy: Copy; version: string; onClose: () => void }) {
  return (
    <div className="sheet-backdrop" onClick={onClose}>
      <section className="about" role="dialog" aria-labelledby="about-title" onClick={(event) => event.stopPropagation()}>
        <img src="/logo.png" alt="" width={86} height={86} />
        <h2 id="about-title">AccountHub</h2>
        <p>{copy.version(version)}</p>
        <p className="muted">{copy.aboutBody}</p>
        <a href="https://github.com/zhengsaihong" target="_blank" rel="noreferrer">https://github.com/zhengsaihong</a>
        <p className="fine">Copyright © 2026 zhengsaihong.{"\n"}All rights reserved.</p>
        <button className="primary" type="button" onClick={onClose}>{copy.continue}</button>
      </section>
    </div>
  );
}
