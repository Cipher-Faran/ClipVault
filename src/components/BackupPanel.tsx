import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { openHistory, sealHistory } from "../backup";

export function BackupPanel({ close }: { close: () => void }) {
  const [password, setPassword] = useState("");
  const [file, setFile] = useState<File | null>(null);
  const [mode, setMode] = useState<"export" | "restore">("export");
  const [busy, setBusy] = useState(false);
  const [message, setMessage] = useState("");
  async function submit() {
    setBusy(true);
    setMessage("");
    try {
      if (mode === "export") {
        const entries = await invoke<unknown[]>("export_history");
        const blob = await sealHistory(entries, password);
        const path = await invoke<string>("save_backup", await blob.arrayBuffer());
        setMessage("Backup saved to " + path);
      } else if (file) {
        const entries = await openHistory(await file.arrayBuffer(), password);
        const added = await invoke<number>("restore_history", { entries });
        setMessage("Restored " + added + " clips. Existing and expired entries were skipped.");
      }
      setPassword("");
    } catch (error) { setMessage(String(error)); }
    finally { setBusy(false); }
  }
  return <section className="tools-panel" aria-label="History backup">
    <div className="toolbar"><strong>History backup</strong><button onClick={close} disabled={busy}>Close</button></div>
    <form onSubmit={e => { e.preventDefault(); void submit(); }}>
      <select aria-label="Backup action" disabled={busy} value={mode} onChange={e => {setMode(e.target.value as typeof mode);setMessage("");}}>
        <option value="export">Create backup</option><option value="restore">Restore backup</option>
      </select>
      {mode === "restore" && <input aria-label="Backup file" type="file" accept=".cvbackup" required onChange={e => setFile(e.target.files?.[0] ?? null)} />}
      <input aria-label="Backup password" placeholder="Backup password" type="password" autoComplete={mode === "export" ? "new-password" : "current-password"} required minLength={mode === "export" ? 10 : 1}
        value={password} onChange={e => setPassword(e.target.value)} />
      <button disabled={busy}>{busy ? "Working..." : mode === "export" ? "Save encrypted backup" : "Merge history"}</button>
    </form>
    <p role="status">{message || (mode === "export" ? "Use at least 10 characters. Keep the password to restore this file." : "Existing clips are kept. Unlock the vault to restore private clips.")}</p>
  </section>;
}
