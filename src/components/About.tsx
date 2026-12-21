import { useCopy } from "../i18n";

export function About() {
  const copy = useCopy();

  return (
    <main className="about-window" data-tauri-drag-region>
      <img src="/logo.png" alt="" width="64" height="64" />
      <h1>AccountHub</h1>
      <p className="about-version">{copy.version("2.0.0")}</p>
      <p className="about-description">{copy.aboutBody}</p>
      <a href="https://github.com/zhengsaihong" target="_blank" rel="noreferrer">
        https://github.com/zhengsaihong
      </a>
      <p className="about-copyright">
        Copyright © 2026 zhengsaihong.
        <br />
        All rights reserved.
      </p>
    </main>
  );
}
