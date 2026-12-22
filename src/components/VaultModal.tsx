import { Sheet } from "./Sheet";
import React, { useState } from "react";
import { Eye, EyeOff, Lock, ShieldCheck, X } from "lucide-react";

interface VaultModalProps {
  hasPassphrase: boolean;
  onClose: () => void;
  onSetupPassphrase: (passphrase: string) => Promise<void>;
  onUnlock: (passphrase: string) => Promise<boolean>;
}

export const VaultModal: React.FC<VaultModalProps> = ({
  hasPassphrase,
  onClose,
  onSetupPassphrase,
  onUnlock,
}) => {
  const [passphrase, setPassphrase] = useState("");
  const [confirm, setConfirm] = useState("");
  const [showPass, setShowPass] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    if (!hasPassphrase) {
      if (passphrase.trim().length < 4) {
        setError("Master PIN must be at least 4 characters.");
        return;
      }
      if (passphrase !== confirm) {
        setError("Master PINs do not match.");
        return;
      }
      setLoading(true);
      try {
        await onSetupPassphrase(passphrase);
        onClose();
      } catch (err) {
        setError(String(err));
      } finally {
        setLoading(false);
      }
    } else {
      setLoading(true);
      try {
        const ok = await onUnlock(passphrase);
        if (ok) {
          onClose();
        } else {
          setError("Incorrect Master PIN. Please try again.");
        }
      } catch (err) {
        setError(String(err));
      } finally {
        setLoading(false);
      }
    }
  };

  return (
    <Sheet label="Private vault" close={onClose}>
      <div
        className="w-full max-w-md rounded-2xl border border-white/10 bg-[#161923] p-6 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="mb-4 flex items-center justify-between">
          <div className="flex items-center gap-2.5">
            <div className="flex h-9 w-9 items-center justify-center rounded-lg bg-rose-500/15 text-rose-400">
              {hasPassphrase ? (
                <Lock className="h-4 w-4" />
              ) : (
                <ShieldCheck className="h-4 w-4" />
              )}
            </div>
            <div>
              <h2 className="text-sm font-semibold text-slate-100">
                {hasPassphrase ? "Unlock Private Vault" : "Set Master PIN"}
              </h2>
              <p className="text-xs text-slate-400">
                {hasPassphrase
                  ? "Enter your PIN to open your private clips."
                  : "Choose a PIN to protect your private clips."}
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

        <form onSubmit={handleSubmit} className="space-y-3">
          <div className="relative">
            <input
              data-initial-focus
              aria-label="Master PIN"
              autoFocus
              type={showPass ? "text" : "password"}
              value={passphrase}
              onChange={(e) => setPassphrase(e.target.value)}
              placeholder="Enter Master PIN"
              className="w-full rounded-xl border border-white/10 bg-[#0F1117] px-3.5 py-2.5 pr-10 text-sm text-slate-100 placeholder-slate-500 focus:border-indigo-500 focus:outline-none"
            />
            <button
              type="button"
              aria-label={showPass ? "Hide PIN" : "Show PIN"}
              onClick={() => setShowPass((prev) => !prev)}
              className="absolute right-3 top-1/2 -translate-y-1/2 text-slate-400 hover:text-slate-200"
            >
              {showPass ? (
                <EyeOff className="h-4 w-4" />
              ) : (
                <Eye className="h-4 w-4" />
              )}
            </button>
          </div>

          {!hasPassphrase && (
            <input
              type={showPass ? "text" : "password"}
              value={confirm}
              onChange={(e) => setConfirm(e.target.value)}
              placeholder="Confirm Master PIN"
              className="w-full rounded-xl border border-white/10 bg-[#0F1117] px-3.5 py-2.5 text-sm text-slate-100 placeholder-slate-500 focus:border-indigo-500 focus:outline-none"
            />
          )}

          {error && <p className="text-xs text-rose-400">{error}</p>}

          <div className="flex justify-end gap-2 pt-2">
            <button
              type="button"
              onClick={onClose}
              className="rounded-lg px-3 py-1.5 text-xs font-medium text-slate-400 hover:bg-white/[0.05] hover:text-slate-200"
            >
              Cancel
            </button>
            <button
              type="submit"
              disabled={loading || !passphrase}
              className="rounded-lg bg-rose-500 px-4 py-1.5 text-xs font-medium text-white transition-colors hover:bg-rose-400 disabled:opacity-50"
            >
              {hasPassphrase ? "Unlock Vault" : "Save Master PIN"}
            </button>
          </div>
        </form>
      </div>
    </Sheet>
  );
};
