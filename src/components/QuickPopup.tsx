import { Sheet } from "./Sheet";
import React, { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ArrowDown, ArrowUp, Check, Copy, CornerDownLeft, Plus, Search, X } from "lucide-react";
import { ClipItem } from "../types";

interface QuickPopupProps {
  mode: "create" | "inspect";
  clip?: ClipItem | null;
  onClose: () => void;
  onCreate?: (content: string, isVault: boolean,pin:boolean) => Promise<void>;
  onCopy?: (content: string,id:number) => void;
}

export const QuickPopup: React.FC<QuickPopupProps> = ({
  mode,
  clip,
  onClose,
  onCreate,
  onCopy,
}) => {
  const [text, setText] = useState("");
  const [pin,setPin]=useState(false);
  const [saveToVault, setSaveToVault] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [copied, setCopied] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!onCreate || !text.trim()) return;
    setSubmitting(true);
    setError(null);
    try {
      await onCreate(text, saveToVault,pin && !saveToVault);
      onClose();
    } catch (err) {
      setError(String(err));
    } finally {
      setSubmitting(false);
    }
  };

  const handleCopy = () => {
    if (!clip || !onCopy) return;
    onCopy(clip.content,clip.id);
    setCopied(true);
    setTimeout(() => setCopied(false), 1500);
  };

  return (
    <Sheet label="Clip editor" close={onClose}>
      <div
        className="w-full max-w-xl rounded-2xl border border-white/10 bg-[#161923] p-5 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="mb-4 flex items-center justify-between">
          <h2 className="text-base font-semibold text-slate-100">
            {mode === "create" ? "New clip" : "Clip Preview"}
          </h2>
          <button
            aria-label="Close dialog"
            onClick={onClose}
            className="rounded-lg p-1.5 text-slate-400 hover:bg-white/[0.06] hover:text-slate-200"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        {mode === "create" ? (
          <form onSubmit={handleSubmit} className="space-y-4">
            <textarea
              autoFocus
              data-initial-focus
              aria-label="Clip text"
              rows={6}
              value={text}
              onChange={(e) => setText(e.target.value)}
              placeholder="Paste or type text, URL, email, code snippet, or secret..."
              className="w-full rounded-xl border border-white/10 bg-[#0F1117] p-3 text-sm text-slate-100 placeholder-slate-500 focus:border-indigo-500 focus:outline-none"
            />
            {!saveToVault && <label className="flex gap-2 text-xs"><input type="checkbox" checked={pin} onChange={e=>setPin(e.target.checked)}/>Pin as quick snippet</label>}
            {error && <p className="text-xs text-rose-400">{error}</p>}
            <div className="flex items-center justify-between">
              <label className="flex items-center gap-2 text-xs text-slate-300 cursor-pointer">
                <input
                  type="checkbox"
                  checked={saveToVault}
                  onChange={(e) => setSaveToVault(e.target.checked)}
                  className="rounded border-white/20 bg-[#0F1117] text-indigo-500 focus:ring-indigo-500"
                />
                <span>Save in vault</span>
              </label>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={onClose}
                  className="rounded-lg px-3 py-1.5 text-xs font-medium text-slate-400 hover:bg-white/[0.05] hover:text-slate-200"
                >
                  Cancel
                </button>
                <button
                  type="submit"
                  disabled={submitting || !text.trim()}
                  className="inline-flex items-center gap-1.5 rounded-lg bg-indigo-500 px-3.5 py-1.5 text-xs font-medium text-white transition-colors hover:bg-indigo-400 disabled:opacity-50"
                >
                  <Plus className="h-3.5 w-3.5" />
                  <span>Save Clip</span>
                </button>
              </div>
            </div>
          </form>
        ) : (
          clip && (
            <div className="space-y-4">
              <div className="max-h-80 overflow-y-auto rounded-xl border border-white/[0.06] bg-[#0F1117] p-4 font-mono text-xs leading-relaxed text-slate-200 whitespace-pre-wrap break-words">
                {clip.content}
              </div>
              <div className="flex items-center justify-between">
                <span className="text-xs text-slate-500">
                  Category: <span className="text-slate-300">{clip.category}</span> •{" "}
                  {clip.content.length} chars
                </span>
                <button
                  onClick={handleCopy}
                  className="inline-flex items-center gap-1.5 rounded-lg bg-indigo-500 px-3.5 py-1.5 text-xs font-medium text-white transition-colors hover:bg-indigo-400"
                >
                  {copied ? (
                    <>
                      <Check className="h-3.5 w-3.5" />
                      <span>Copied</span>
                    </>
                  ) : (
                    <>
                      <Copy className="h-3.5 w-3.5" />
                      <span>Copy Full Clip</span>
                    </>
                  )}
                </button>
              </div>
            </div>
          )
        )}
      </div>
    </Sheet>
  );
};

export const SpotlightWindow: React.FC = () => {
  const [query, setQuery] = useState("");
  const [clips, setClips] = useState<ClipItem[]>([]);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  const loadClips = useCallback(async (search: string) => {
    try {
      const result = await invoke<ClipItem[]>("get_clips", {
        folder: "all",
        search: search.trim() ? search : null,
      });
      setClips(result.filter(item => item.clip_type !== "image").slice(0, 30));
      setSelectedIndex(0);
    } catch (err) {
      console.error("Quick-Paste fetch error:", err);
    }
  }, []);

  useEffect(() => {
    loadClips(query);
  }, [query, loadClips]);

  useEffect(() => {
    const unlistenOpen = listen("quick-paste-opened", () => {
      setQuery("");
      loadClips("");
      setTimeout(() => inputRef.current?.focus(), 20);
    });
    const unlistenAdded = listen("clip-added", () => loadClips(query));
    const unlistenUpdated = listen("clips-updated", () => loadClips(query));
    return () => {
      unlistenOpen.then((u) => u());
      unlistenAdded.then((u) => u());
      unlistenUpdated.then((u) => u());
    };
  }, [loadClips, query]);

  useEffect(() => {
    document.querySelector(".spotlight [data-active=true]")?.scrollIntoView({block:"nearest"});
  }, [selectedIndex]);

  const pasteSelected = async (clip: ClipItem | undefined) => {
    if (!clip) return;
    await invoke("paste_clip", { id: clip.id, content: clip.content });
  };

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      setSelectedIndex((prev) =>
        clips.length === 0 ? 0 : (prev + 1) % clips.length,
      );
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setSelectedIndex((prev) =>
        clips.length === 0 ? 0 : (prev - 1 + clips.length) % clips.length,
      );
    } else if (e.key === "Enter") {
      e.preventDefault();
      pasteSelected(clips[selectedIndex]);
    } else if (e.key === "Escape") {
      e.preventDefault();
      invoke("hide_quick_paste");
    }
  };

  return <div className="spotlight" onKeyDown={handleKeyDown}>
    <header><div className="spotlight-title"><img width="26" height="26" alt="" src="/zyphclip.png"/><h1>Quick Paste</h1></div>
      <button aria-label="Close Quick Paste" onClick={()=>invoke("hide_quick_paste")}><X/></button></header>
    <label className="spotlight-search"><Search/><input ref={inputRef} autoFocus value={query}
      aria-label="Search Quick Paste" placeholder="Find a clip to paste..." onChange={e=>setQuery(e.target.value)}
      role="combobox" aria-expanded="true" aria-controls="paste-results"
      aria-activedescendant={clips[selectedIndex] ? "result-"+clips[selectedIndex].id : undefined}/></label>
    <div className="spotlight-results" id="paste-results" role="listbox" aria-label="Matching clips">
      {clips.length===0 ? <p>No matching clips</p> : clips.map((clip,i)=>
        <button key={clip.id} id={"result-"+clip.id} role="option" aria-selected={i===selectedIndex} data-active={i===selectedIndex}
          onMouseMove={()=>setSelectedIndex(i)} onClick={()=>pasteSelected(clip)}>
          <span>{clip.content.replace(/\s+/g," ")}</span><small>{clip.category}</small>
        </button>)}
    </div>
    <footer><span><ArrowUp/><ArrowDown/>Select</span><span><CornerDownLeft/>Paste</span><span><kbd>Esc</kbd>Close</span></footer>
  </div>;
};
