import { Sheet } from "./Sheet";
import React, { useState } from "react";
import { Plus, ShieldBan, Trash2, X } from "lucide-react";

interface SettingsModalProps {
  blacklist: string[];
  onClose: () => void;
  onAddApp: (appName: string) => Promise<void>;
  onRemoveApp: (appName: string) => Promise<void>;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  blacklist,
  onClose,
  onAddApp,
  onRemoveApp,
}) => {
  const [newApp, setNewApp] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [submitting, setSubmitting] = useState(false);

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    const trimmed = newApp.trim();
    if (!trimmed) return;
    setError(null);
    setSubmitting(true);
    try {
      await onAddApp(trimmed);
      setNewApp("");
    } catch (err) {
      setError(String(err));
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <Sheet label="Privacy settings" close={onClose}>
      <div
        className="w-full max-w-lg rounded-2xl border border-white/10 bg-[#161923] p-6 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="mb-4 flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <div className="flex h-9 w-9 items-center justify-center rounded-lg bg-indigo-500/15 text-indigo-400">
              <ShieldBan className="h-4 w-4" />
            </div>
            <div>
              <h2 className="text-sm font-semibold text-slate-100">
                Privacy settings
              </h2>
              <p className="text-xs text-slate-400">
                ZyphClip ignores anything copied while these apps or windows are active.
              </p>
            </div>
          </div>
          <button
            aria-label="Close dialog"
            onClick={onClose}
            className="rounded-lg p-1.5 text-slate-400 hover:bg-white/[0.06] hover:text-slate-200"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <form onSubmit={handleAdd} className="mb-4 flex gap-2">
          <input
            data-initial-focus
            aria-label="Application to exclude"
            autoFocus
            type="text"
            value={newApp}
            onChange={(e) => setNewApp(e.target.value)}
            placeholder="Add app or window keyword (e.g. KeePass, Bitwarden, Incognito)"
            className="flex-1 rounded-xl border border-white/10 bg-[#0F1117] px-3.5 py-2 text-sm text-slate-100 placeholder-slate-500 focus:border-indigo-500 focus:outline-none"
          />
          <button
            type="submit"
            disabled={submitting || !newApp.trim()}
            className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-500 px-3.5 py-2 text-xs font-medium text-white transition-colors hover:bg-indigo-400 disabled:opacity-50"
          >
            <Plus className="h-3.5 w-3.5" />
            <span>Exclude</span>
          </button>
        </form>

        {error && <p className="mb-3 text-xs text-rose-400">{error}</p>}

        <div className="max-h-60 overflow-y-auto space-y-1.5 pr-1">
          {blacklist.length === 0 ? (
            <p className="py-6 text-center text-xs text-slate-500">
              No excluded apps configured.
            </p>
          ) : (
            blacklist.map((appName) => (
              <div
                key={appName}
                className="flex items-center justify-between rounded-xl border border-white/[0.06] bg-[#0F1117]/70 px-3.5 py-2"
              >
                <span className="text-sm text-slate-200">{appName}</span>
                <button
                  onClick={() => onRemoveApp(appName)}
                  title={`Remove ${appName}`}
                  className="rounded-lg p-1.5 text-slate-400 hover:bg-rose-500/10 hover:text-rose-300"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            ))
          )}
        </div>
      </div>
    </Sheet>
  );
};
