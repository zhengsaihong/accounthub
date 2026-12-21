import { invoke } from "@tauri-apps/api/core";
import type { Copy } from "../i18n";
import { useAccountStore } from "../hooks/useAccountStore";

export function PermissionCheck({ copy, onClose }: { copy: Copy; onClose: () => void }) {
  const scanned = useAccountStore((state) => state.scanned);
  const scanning = useAccountStore((state) => state.scanning);
  const scanFailed = useAccountStore((state) => state.scanFailed);
  const status = useAccountStore((state) => state.status);
  const ready = useAccountStore((state) => state.readyChannels);
  const failed = useAccountStore((state) => state.failedChannels);
  const blocked = useAccountStore((state) => state.blockedChannels);
  const meta = useAccountStore((state) => state.meta);
  const scan = useAccountStore((state) => state.scan);
  const chooseFolder = useAccountStore((state) => state.chooseFolder);
  const required = meta?.accessibilityRequired ?? false;
  const granted = meta?.accessibilityGranted ?? false;

  let fileStatus = copy.finding;
  let fileTone = "pending";
  if (scanFailed) {
    fileStatus = copy.readFailed;
    fileTone = "warn";
  } else if (scanned && ready.length === 0 && failed.length === 0) {
    fileStatus = copy.noChrome;
    fileTone = "warn";
  } else if (scanned && failed.length === 0) {
    fileStatus = copy.readable;
    fileTone = "ok";
  } else if (scanned && blocked.length > 0) {
    fileStatus = ready.length === 0 ? copy.accessBlocked : copy.someBlocked;
    fileTone = "warn";
  } else if (scanned) {
    fileStatus = ready.length === 0 ? copy.readFailed : copy.someReadFailed;
    fileTone = "warn";
  }

  return (
    <div className="sheet-backdrop">
      <section className="permission" role="dialog" aria-labelledby="permission-title">
        <h2 id="permission-title">{copy.permissionCheck}</h2>
        <div className="permission-block">
          <h3>{copy.fileAccess}</h3>
          <p>{copy.fileAccessDesc}</p>
          <p className={fileTone}>{fileStatus}</p>
          {scanned && failed.length > 0 && <p className="muted">{copy.chooseFolderHelp}</p>}
          {scanned && failed.length > 0 && (
            <div className="row">
              {blocked.length > 0 && required && (
                <button type="button" onClick={() => invokeOpen("open_file_settings")}>{copy.fileSettings}</button>
              )}
              <button type="button" disabled={scanning} onClick={() => void chooseFolder()}>{copy.chooseFolder}</button>
            </div>
          )}
        </div>
        <hr />
        <div className="permission-block">
          <h3>{copy.accessibility}</h3>
          {required ? (
            <>
              <p>{copy.accessibilityDesc}</p>
              <p className={granted ? "ok" : "warn"}>{granted ? copy.enabled : copy.permissionNeeded}</p>
              {!granted && (
                <button type="button" onClick={() => invokeOpen("open_accessibility_settings")}>{copy.accessibilitySettings}</button>
              )}
            </>
          ) : (
            <p>{copy.windowsAccessibility}</p>
          )}
        </div>
        {status === "save-failed" && <p role="alert" className="warn">{copy.saveFailed}</p>}
        <div className="permission-actions">
          <button type="button" disabled={scanning} onClick={() => void scan()}>{copy.checkAgain}</button>
          {scanning && scanned && <span className="spinner" aria-hidden="true" />}
          <button className="primary" type="button" disabled={!scanned || scanning} onClick={onClose}>{copy.continue}</button>
        </div>
      </section>
    </div>
  );
}

function invokeOpen(command: "open_file_settings" | "open_accessibility_settings") {
  void invoke(command);
}
