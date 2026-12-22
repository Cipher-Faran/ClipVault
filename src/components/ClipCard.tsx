import { Sheet } from "./Sheet";
import { redactContacts } from "../redact";
import React, { useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  Check,
  Copy,
  Download,
  Eye,
  EyeOff,
  File,
  Braces, Image as ImageIcon, Link2, Mail, MoreHorizontal, Palette, Text as TextIcon, ListPlus, X,

  Flame,
  FolderOpen,
  Lock,
  Pin,
  QrCode,
  Timer,
  Trash2,

} from "lucide-react";
import { ClipItem } from "../types";

interface ClipCardProps {
  pick?: {rank:number;toggle:()=>void};
  clip: ClipItem;
  selected: boolean;
  onSelect?: () => void;
  onQueue: (clip: ClipItem) => void;
  queued: boolean;
  isVaultUnlocked: boolean;
  onCopy: (content: string, id?: number) => Promise<void>;
  onTogglePin: (id: number) => void;
  onSetSelfDestruct: (
    id: number,
    burnAfterPaste: boolean,
    ttlSeconds: number | null,
  ) => void;
  onDelete: (id: number) => void;
  onMoveToVault: (id: number) => void;
  onShowQr: (clip: ClipItem) => void;
  onInspect: (clip: ClipItem) => void;
}

interface ImageMeta {
  source_app?: string;
  url_cleaned?:boolean;
  width?: number;
  height?: number;
  file_path?: string;
}

interface FileMeta {
  file_name?: string;
  file_path?: string;
  file_size?: number;
  extension?: string;
  file_count?: number;
}

interface ColorMeta {
  color?: string;
}

const TYPES = {
  email: {name:"Email", icon:Mail}, url: {name:"Link", icon:Link2}, code:{name:"Code", icon:Braces},
  image:{name:"Image", icon:ImageIcon}, file:{name:"File", icon:File}, color:{name:"Color", icon:Palette},
  secret:{name:"Private", icon:Lock}, text:{name:"Text", icon:TextIcon},
};
function formatRelativeTime(isoString: string): string {
  const date = new Date(isoString);
  const diffSec = Math.floor((Date.now() - date.getTime()) / 1000);
  if (Number.isNaN(diffSec) || diffSec < 5) return "Just now";
  if (diffSec < 60) return `${diffSec}s ago`;
  const diffMin = Math.floor(diffSec / 60);
  if (diffMin < 60) return `${diffMin}m ago`;
  const diffHr = Math.floor(diffMin / 60);
  if (diffHr < 24) return `${diffHr}h ago`;
  return date.toLocaleDateString();
}

function formatBytes(bytes: number): string {
  if (!bytes || bytes < 1024) return `${bytes || 0} B`;
  const kb = bytes / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KB`;
  const mb = kb / 1024;
  if (mb < 1024) return `${mb.toFixed(1)} MB`;
  return `${(mb / 1024).toFixed(2)} GB`;
}

export const ClipCard: React.FC<ClipCardProps> = ({
  clip,
  pick, onQueue, queued, selected, onSelect,
  isVaultUnlocked,
  onCopy,
  onTogglePin,
  onSetSelfDestruct,
  onDelete,
  onMoveToVault,
  onShowQr,
  onInspect,
}) => {
  const [copied, setCopied] = useState(false);
  const [revealed, setRevealed] = useState(false);
  const [actions, setActions] = useState(false);

  const [statusNote, setStatusNote] = useState<string | null>(null);
  const [remainingMs, setRemainingMs] = useState<number | null>(null);

  useEffect(() => {
    if (!clip.expires_at) {
      setRemainingMs(null);
      return;
    }

    const updateRemaining = () => {
      const diff = Math.max(
        0,
        new Date(clip.expires_at!).getTime() - Date.now(),
      );
      setRemainingMs(diff);
    };

    updateRemaining();
    const interval = setInterval(updateRemaining, 200);
    return () => clearInterval(interval);
  }, [clip.expires_at]);

  const parsedMeta = useMemo(() => {
    if (!clip.metadata) return null;
    try {
      return JSON.parse(clip.metadata) as ImageMeta & FileMeta & ColorMeta;
    } catch {
      return null;
    }
  }, [clip.metadata]);

  const type = clip.is_vault ? TYPES.secret : TYPES[clip.category as keyof typeof TYPES] ?? TYPES.text;
  const Icon = type.icon;
  const isSensitive = clip.is_vault || clip.category === "secret";
  const isLockedVaultItem = clip.is_vault && !isVaultUnlocked;
  const isSecretMasked = isLockedVaultItem || (isSensitive && !revealed);


  const remainingSec =
    remainingMs !== null ? Math.ceil(remainingMs / 1000) : null;
  const totalTtlMs = (clip.ttl_seconds ?? 60) * 1000;
  const progressPct =
    remainingMs !== null && totalTtlMs > 0
      ? Math.max(0, Math.min(100, (remainingMs / totalTtlMs) * 100))
      : 0;

  const showTempNote = (msg: string) => {
    setStatusNote(msg);
    setTimeout(() => setStatusNote(null), 1800);
  };

  const handleCopy = async (e: React.MouseEvent) => {
    e.stopPropagation();
    if (isLockedVaultItem) return;
    if (clip.clip_type === "image" && parsedMeta?.file_path) {
      invoke("copy_image", { id: clip.id })
        .then(() => {
          setCopied(true);
          showTempNote("Image copied");
          setTimeout(() => setCopied(false), 1500);
        })
        .catch(() => showTempNote("Copy failed"));
      return;
    }
    try { if(clip.clip_type==="file") await invoke("copy_file_clip",{id:clip.id}); else await onCopy(clip.content, clip.id); } catch { showTempNote("Copy failed"); return; }
    setCopied(true);
    setTimeout(() => setCopied(false), 1500);
  };

  const handleSavePng = async (e: React.MouseEvent) => {
    e.stopPropagation();
    if (!parsedMeta?.file_path) return;
    try {
      await invoke<string>("save_image_png", { id: clip.id });
      showTempNote("Saved to Downloads");
    } catch {
      showTempNote("Save failed");
    }
  };

  const handleRevealFolder = async (e: React.MouseEvent) => {
    e.stopPropagation();
    if (!parsedMeta?.file_path) return;
    try {
      await invoke("reveal_in_folder", { path: parsedMeta.file_path });
    } catch {
      showTempNote("File not found");
    }
  };

  const applyTransform = async (
    kind: "plain" | "json" | "b64enc" | "b64dec" | "upper" | "lower",
  ) => {
    let out = clip.content;
    let label = "Copied!";
    try {
      if (kind === "plain") {
        out = clip.content.replace(/<br\s*\/?>|<\/(?:p|div|li)>/gi,"\n").replace(/<\/?[a-z][^>]*>/gi, "").replace(/\u00a0/g, " ").trim();
        label = "Plain text copied";
      } else if (kind === "json") {
        out = JSON.stringify(JSON.parse(clip.content), null, 2);
        label = "Formatted JSON copied";
      } else if (kind === "b64enc") {
        out = btoa(unescape(encodeURIComponent(clip.content)));
        label = "Base64 encoded";
      } else if (kind === "b64dec") {
        out = decodeURIComponent(escape(atob(clip.content.trim())));
        label = "Base64 decoded";
      } else if (kind === "upper") {
        out = clip.content.toUpperCase();
        label = "UPPERCASE copied";
      } else if (kind === "lower") {
        out = clip.content.toLowerCase();
        label = "lowercase copied";
      }
      await onCopy(out, clip.id);
      showTempNote(label);
    } catch {
      showTempNote("Could not transform or copy this clip");
    }

  };

  const [reading,setReading]=React.useState(false);
  async function extract(){
    setReading(true);
    try {
      const text=await invoke<string>("extract_text",{id:clip.id});
      await onCopy(text,clip.id);
      showTempNote("Text copied");
    } catch(e){showTempNote(String(e));}
    finally{setReading(false);}
  }
  const preview = isSecretMasked ? "Private clip" : clip.clip_type === "file" ? parsedMeta?.file_name || clip.content : clip.content;
  const canInspect = clip.clip_type === "text" && !isSecretMasked;
  const closeActions = () => setActions(false);
  return <article data-selected={pick?!!pick.rank:selected} data-clip-id={clip.id} className="clip-tile" data-kind={clip.is_vault ? "secret" : clip.category} data-pinned={clip.is_pinned}>
    <header><span className="kind"><Icon/>{type.name}</span>
      <div className="tile-actions">
        {pick ? <button aria-label="Select text clip" aria-pressed={!!pick.rank} onClick={pick.toggle}>{pick.rank||"○"}</button> :
          !isLockedVaultItem && <button title="Share QR" onClick={()=>onShowQr(clip)}><QrCode/></button>}
        {!clip.is_vault && <button title={clip.is_pinned ? "Unpin" : "Pin clip"} aria-pressed={clip.is_pinned} onClick={()=>onTogglePin(clip.id)}><Pin/></button>}
        <button title="Clip actions" onClick={()=>setActions(true)}><MoreHorizontal/></button>
      </div>
    </header>
    <button className="tile-preview" aria-label={canInspect ? "Inspect "+type.name.toLowerCase()+" clip" : "Open clip actions"} onClick={pick ? pick.toggle : onSelect && !clip.is_vault ? onSelect : ()=>canInspect ? onInspect(clip) : setActions(true)}>
      {clip.clip_type === "image" && !isSecretMasked ? <img src={clip.content} alt="Copied image"/> :
        <>{clip.category==="color" && !isSecretMasked && <i className="swatch" style={{backgroundColor:parsedMeta?.color || clip.content}}/>}<span>{preview}</span></>}
    </button>
    {parsedMeta?.url_cleaned && <small className="clean-badge" title="Tracking parameters detected & removed">Tracking removed</small>}
    <footer><div className="clip-origin" title={clip.updated_at}>
      <span className="source-badge">{parsedMeta?.source_app || "Local"}</span>
      {remainingSec !== null ? <><Timer/>{remainingSec}s</> : clip.burn_after_paste ? <><Flame/>Burn after paste</> : null}
    </div><button className="copy-chip" aria-label={clip.clip_type==="image"?"Copy image":clip.clip_type==="file"?"Copy file":"Copy clip"} data-copied={copied} disabled={isLockedVaultItem} onClick={handleCopy}>
      {copied ? <Check key="check"/> : <Copy key="copy"/>}{copied ? "Copied" : "Copy"}</button></footer>
    {!isLockedVaultItem && <div className="quick-tools">
      {clip.clip_type==="image" && <button disabled={reading} title="Extract text locally using Windows OCR" onClick={extract}>{reading?"Reading...":"Extract text"}</button>}
      {!clip.is_vault && <button title="Add this item to the paste queue" disabled={queued} onClick={()=>onQueue(clip)}>{queued?"Queued":"Add to queue"}</button>}
      {clip.clip_type==="text" && <button title="Plain text, JSON, Base64 and case tools" onClick={()=>setActions(true)}>Transform</button>}
      {clip.clip_type==="text" && <button title="Copy with recognizable sensitive data masked" onClick={()=>onCopy(redactContacts(clip.content),clip.id).then(()=>showTempNote("Redacted copy ready")).catch(()=>showTempNote("Copy failed"))}>Redact</button>}
    </div>}
    {statusNote && <div role="status" className="clip-note">{statusNote}</div>}
    {remainingSec !== null && <i className="expiry-track"><i style={{width:progressPct+"%"}}/></i>}
    {actions && <Sheet label="Clip actions" close={closeActions}><div className="action-sheet">
      <header><div><span className="kind"><Icon/>{type.name}</span><h2>Clip actions</h2></div><button aria-label="Close actions" onClick={closeActions}><X/></button></header>
      <div className="action-preview">{clip.clip_type==="image" && !isSecretMasked ? <img src={clip.content} alt="Clipboard preview"/> : preview}</div>
      <small>{formatRelativeTime(clip.updated_at)}{parsedMeta?.source_app && " / "+parsedMeta.source_app}
        {clip.clip_type==="file" && " / "+formatBytes(parsedMeta?.file_size ?? 0)}
        {clip.clip_type==="image" && " / "+parsedMeta?.width+" x "+parsedMeta?.height}
        {clip.tags.filter(tag=>tag!==clip.category).map(tag=>" / "+tag)}</small>
      <div className="action-grid">
        {clip.clip_type==="image" && !isLockedVaultItem && <button disabled={reading} onClick={extract}>{reading?"Reading…":"Extract Text (OCR)"}</button>}
        <button onClick={handleCopy} disabled={isLockedVaultItem}><Copy/>{copied ? "Copied" : clip.clip_type==="file" ? "Copy file" : "Copy clip"}</button>
        {!clip.is_vault && <button disabled={queued} onClick={()=>{onQueue(clip);closeActions();}}><ListPlus/>{queued?"Queued":"Add to queue"}</button>}
        {clip.clip_type==="text" && !isLockedVaultItem && <>
          <button onClick={()=>{closeActions();onShowQr(clip);}}><QrCode/>Share QR</button>
          {redactContacts(clip.content)!==clip.content && <button onClick={async()=>{try{await onCopy(redactContacts(clip.content),clip.id);showTempNote("Redacted copy ready");}catch{showTempNote("Copy failed");}}}><EyeOff/>Copy redacted</button>}
        </>}
        {isSensitive && isVaultUnlocked && <button onClick={()=>setRevealed(!revealed)}>{revealed?<EyeOff/>:<Eye/>}{revealed?"Hide":"Reveal"}</button>}
        {["image","file"].includes(clip.clip_type) && !isLockedVaultItem && <button onClick={()=>{closeActions();onShowQr(clip);}}><QrCode/>Share QR</button>}
        {clip.clip_type==="image" && !isLockedVaultItem && <button onClick={handleSavePng}><Download/>Save PNG</button>}
        {clip.clip_type==="file" && !isLockedVaultItem && <button onClick={handleRevealFolder}><FolderOpen/>Reveal in folder</button>}
        {!clip.is_vault && <button onClick={()=>{closeActions();onMoveToVault(clip.id);}}><Lock/>Move to vault</button>}
      </div>
      {clip.clip_type==="text" && !isLockedVaultItem && <label>Copy transformed text<select value="" onChange={e=>void applyTransform(e.target.value as Parameters<typeof applyTransform>[0])}>
        <option value="" disabled>Choose a transformation</option>{([["plain","Plain text"],["json","Pretty JSON"],["b64enc","Encode Base64"],["b64dec","Decode Base64"],["upper","Uppercase"],["lower","Lowercase"]]).map(([v,t])=><option key={v} value={v}>{t}</option>)}</select></label>}
      <label>Expiry<select value={clip.ttl_seconds ?? ""} onChange={e=>onSetSelfDestruct(clip.id,clip.burn_after_paste,Number(e.target.value)||null)}>
        <option value="">Keep in history</option>{[15,30,60,300].map(secs=><option key={secs} value={secs}>{secs<60?secs+" seconds":secs/60+" min"}</option>)}</select></label>
      <label className="burn-check"><input type="checkbox" checked={clip.burn_after_paste} onChange={()=>onSetSelfDestruct(clip.id,!clip.burn_after_paste,clip.ttl_seconds)}/>Burn after paste</label>
      <footer><span role="status">{statusNote}</span><button className="danger" onClick={()=>onDelete(clip.id)}><Trash2/>Delete clip</button></footer>
    </div></Sheet>}
  </article>;
};
