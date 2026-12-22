import { Sheet } from "./Sheet";
import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { QRCodeSVG } from "qrcode.react";
import { X } from "lucide-react";
import { ClipItem } from "../types";

interface QrModalProps {
  clip: ClipItem | null;
  onClose: () => void;
}

export const QrModal: React.FC<QrModalProps> = ({ clip, onClose }) => {
  const [link, setLink] = useState<{id:number; url:string; expires:number} | null>(null);
  const [wifi,setWifi]=useState(false);
  const [ssid,setSsid]=useState("");
  const [busy,setBusy] = useState(false);
  const [error,setError] = useState("");
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    if (!clip || !["image","file"].includes(clip.clip_type)) return;
    setNow(Date.now());
    setError("");
    const interval = window.setInterval(() => setNow(Date.now()), 1000);
    return () => {
      window.clearInterval(interval);
      void invoke("stop_sharing");
    };
  }, [clip?.id]);
  if (!clip) return null;
  const image = ["image","file"].includes(clip.clip_type);
  const escapeField=(s:string)=>s.replace(/[\\;,:"]/g,"\\$&");
  const value = image ? (link?.id === clip.id && link.expires > now ? link.url : "") : wifi ? (ssid ? "WIFI:T:WPA;S:"+escapeField(ssid)+";P:"+escapeField(clip.content)+";;" : "") : clip.content;
  async function start() {
    if (!clip) return;
    setBusy(true); setError("");
    try {
      const url = await invoke<string>("share_image",{id:clip.id});
      setNow(Date.now());
      setLink({id:clip.id,url,expires:Date.now()+120000});
    } catch(e) { setError(String(e)); } finally { setBusy(false); }
  }

  const fits = new TextEncoder().encode(value).length <= 2000;

  return (
    <Sheet label="Clip QR code" close={onClose}>
      <div
        className="w-full max-w-sm rounded-2xl border border-white/10 bg-[#161923] p-6 shadow-2xl text-center"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="mb-4 flex items-center justify-between">
          <h2 className="text-sm font-semibold text-slate-100">
            Share with QR
          </h2>
          <button
            aria-label="Close dialog"
            onClick={onClose}
            className="rounded-lg p-1.5 text-slate-400 hover:bg-white/[0.06] hover:text-slate-200"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        {!image && <div className="wifi-mode"><label><input type="checkbox" checked={wifi} onChange={e=>setWifi(e.target.checked)}/> Use clip as Wi-Fi password (WPA)</label>
          {wifi && <input aria-label="Network name" placeholder="Network name (SSID)" value={ssid} onChange={e=>setSsid(e.target.value)}/>}</div>}
        <div className="qr-frame mx-auto mb-4 inline-flex rounded-2xl bg-white p-4">
          {value && fits ? <QRCodeSVG value={value} size={200} level="M" /> : <p className="max-w-52 text-sm text-slate-800">{image ? "Start sharing to create a QR code." : wifi && !ssid ? "Enter the network name." : "This clip is too long for one QR code."}</p>}
        </div>

        {image ? (
          <div className="qr-share-controls">
            <p>Connect your phone to the same Wi-Fi. Scan the QR code and download the file on your phone.</p>
            <p role="status">
              {value && link ? "Link expires in " + Math.max(0, Math.ceil((link.expires - now) / 1000)) + " seconds." : "Start a 2-minute sharing session."}
              {" "}Close this panel to stop sharing.
            </p>
            <button className="primary-button" disabled={busy} onClick={start}>
              {busy ? "Starting..." : value ? "Create a new QR code" : "Share for 2 minutes"}
            </button>
            {value && <button className="quiet-button" onClick={onClose}>Stop sharing</button>}
            {error && <p role="alert">{error}</p>}
          </div>
        ) : (
          <p className="line-clamp-2 break-all text-xs text-slate-400">{wifi||clip.is_vault?"Anyone scanning this code can read the secret.":clip.content}</p>
        )}
      </div>
    </Sheet>
  );
};
