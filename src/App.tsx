import {OnboardingTour, INTRO_KEY} from "./components/OnboardingTour";
import { HelpGuide } from "./components/HelpGuide";
import { redactContacts } from "./redact";
import { FilePreview } from "./components/FilePreview";
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { Archive, Clipboard, Grid2X2, Rows3, Sun, Moon, Copy, Check, QrCode, ListOrdered, Lock, LockOpen, Plus, Search, ShieldAlert, SlidersHorizontal, X } from "lucide-react";
import { BackupPanel } from "./components/BackupPanel";
import { ClipCard } from "./components/ClipCard";
import { QrModal } from "./components/QrModal";
import { QuickPopup, SpotlightWindow } from "./components/QuickPopup";
import { SettingsModal } from "./components/SettingsModal";
import { Sidebar } from "./components/Sidebar";
import { VaultModal } from "./components/VaultModal";
import { ClipItem, FolderCounts, SmartFolderId } from "./types";

const FOLDER_TITLES: Record<SmartFolderId, string> = {
  all: "All Clips",
  email: "Emails",
  url: "Links",
  code: "Code Snippets",
  pinned: "Pinned Clips",
  vault: "Private Vault",
};

const DEFAULT_COUNTS: FolderCounts = {
  all: 0,
  email: 0,
  url: 0,
  code: 0,
  secret: 0,
  pinned: 0,
  vault: 0,
};

export function App() {
  const isQuickPasteWindow =
    new URLSearchParams(window.location.search).get("window") === "quick-paste";

  if (isQuickPasteWindow) {
    return <SpotlightWindow />;
  }

  return <MainApp />;
}

function MainApp() {
  const [activeFolder, setActiveFolder] = useState<SmartFolderId>("all");
  const [searchQuery, setSearchQuery] = useState("");
  const [clips, setClips] = useState<ClipItem[]>([]);
  const [counts, setCounts] = useState<FolderCounts>(DEFAULT_COUNTS);
  const [hasPassphrase, setHasPassphrase] = useState(false);
  const [vaultUnlocked, setVaultUnlocked] = useState(false);
  const [isPaused, setIsPaused] = useState(false);
  const [blacklist, setBlacklist] = useState<string[]>([]);

  const [showVaultModal, setShowVaultModal] = useState(false);
  const [showSettingsModal, setShowSettingsModal] = useState(false);
  const [qrClip, setQrClip] = useState<ClipItem | null>(null);
  const [popupState, setPopupState] = useState<{
    mode: "create" | "inspect";
    clip?: ClipItem | null;
  } | null>(null);

  const [filters, setFilters] = useState({ kind: "", day: "", source: "" });
  const [panel, setPanel] = useState<"filters" | "queue" | "backup" | null>(null);
  const [queue, setQueue] = useState<{id: number; label: string}[]>([]);
  const [intro,setIntro]=useState(()=>localStorage.getItem(INTRO_KEY)!=="1");
  const [help,setHelp]=useState(false);
  const [autoDestruct,setAutoDestruct]=useState(true);
  const [stack,setStack] = useState(false);
  const [picks,setPicks] = useState<number[]|null>(null);
  const eligible = clips.filter(c=>c.clip_type==="text" && !c.is_vault);
  const chosen = (picks ?? []).flatMap(id=>eligible.find(c=>c.id===id) ?? []);
  function togglePick(id:number) {
    setPicks(prev=>prev?.includes(id)?prev.filter(n=>n!==id):[...(prev??[]),id]);
  }
  async function merge(){
    try {
      await invoke("copy_clip",{ids:chosen.map(c=>c.id),content:chosen.map(c=>c.content).join("\n")});
      setPicks(null);
      setNotice("Copied "+chosen.length+" clips in selection order.");
    } catch(err){setNotice(String(err));}
  }
  useEffect(()=>setPicks(null),[activeFolder,searchQuery,filters]);
  const queueRef = useRef(queue);
  const pasting = useRef(false);
  const [theme, setTheme] = useState(document.documentElement.dataset.theme);
  const [selectedId, setSelectedId] = useState<number>();
  const [copiedId, setCopiedId] = useState<number>();
  const selected = clips.find(item => item.id === selectedId) ?? clips[0];
  const [layout, setLayout] = useState<"grid" | "list">(() => localStorage.getItem("library-layout") === "grid" ? "grid" : "list");
  const library = useRef<HTMLDivElement>(null);
  const positions = useRef(new Map<string, {x:number; y:number}>());
  useLayoutEffect(() => {
    const next = new Map<string, {x:number; y:number}>();
    const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const animations: Animation[] = [];
    library.current?.querySelectorAll<HTMLElement>("[data-clip-id]").forEach(tile => {
      const id = tile.dataset.clipId!;
      const position = {x:tile.offsetLeft, y:tile.offsetTop};
      const previous = positions.current.get(id);
      if (previous && !reduced && (previous.x !== position.x || previous.y !== position.y)) {
        animations.push(tile.animate([
          { translate: (previous.x-position.x)+"px "+(previous.y-position.y)+"px" },
          { translate: "0 0" }
        ], { duration: 240, easing: "cubic-bezier(.2,.75,.2,1)" }));
      }
      next.set(id,position);
    });
    positions.current = next;
    return () => animations.forEach(animation => animation.cancel());
  }, [clips,layout,activeFolder]);
  const [notice, setNotice] = useState("");
  function updateQueue(next: typeof queue) {
    queueRef.current = next;
    setQueue(next);
  }
  function enqueue(clip: ClipItem) {
    if (queueRef.current.some(item => item.id === clip.id)) return;
    updateQueue([...queueRef.current, { id: clip.id, label: clip.expires_at ? "Timed clip" : clip.content.slice(0, 60) }]);
    setPanel("queue");
  }
  useEffect(() => {
    void invoke<boolean>("get_stack_mode").then(setStack).catch(e=>setNotice(String(e)));
    void invoke<boolean>("get_vault_auto_destruct").then(setAutoDestruct).catch(e=>setNotice(String(e)));
    const cleaned=listen("url-cleaned",()=>setNotice("Tracking parameters detected & removed."));
    const chainChanged=listen<boolean>("stack-changed",({payload})=>{setStack(payload);setPanel("queue");setNotice(payload?"Chain Mode on. Copied text, including sensitive text, goes to the queue.":"Chain Mode off. Quick Paste restored.")});
    const added=listen<[number,string]>("stack-item",({payload:[id,label]})=>updateQueue([...queueRef.current,{id,label}]));
    const burned=listen<number>("clip-burned",({payload:id})=>{
      updateQueue(queueRef.current.filter(item=>item.id!==id));
      setQrClip(c=>c?.id===id?null:c);
      setPopupState(p=>p?.clip?.id===id?null:p);
    });
    const replaced = listen("clipboard-replaced", () => setNotice("Clipboard text changed shortly after a copy. Check the current text before pasting."));
    const next = listen("paste-next", async () => {
      const first = queueRef.current[0];
      if (!first || pasting.current) return;
      pasting.current = true;
      try {
        await invoke("paste_queue_item", { id: first.id });
        updateQueue(queueRef.current.filter(item => item !== first));
      } catch (err) {
        setNotice(String(err));
        if (String(err).includes("no longer available")) updateQueue(queueRef.current.filter(item => item.id !== first.id));
      } finally { pasting.current = false; }
    });
    return () => { void cleaned.then(fn=>fn());void chainChanged.then(fn=>fn()); void burned.then(fn=>fn()); void added.then(fn=>fn()); void replaced.then(fn => fn()); void next.then(fn => fn()); };
  }, []);
  const requestNumber = useRef(0);
  const searchInputRef = useRef<HTMLInputElement>(null);

  const refreshData = useCallback(async () => {
    const request = ++requestNumber.current;
    try {
      const [
        fetchedClips,
        fetchedCounts,
        hasPass,
        unlocked,
        fetchedBlacklist,
        paused,
      ] = await Promise.all([
        invoke<ClipItem[]>("get_clips", {
          folder: activeFolder, filters,
          search: searchQuery.trim() ? searchQuery : null,
        }),
        invoke<FolderCounts>("get_folder_counts"),
        invoke<boolean>("has_vault_passphrase"),
        invoke<boolean>("is_vault_unlocked"),
        invoke<string[]>("get_blacklist"),
        invoke<boolean>("is_monitoring_paused"),
      ]);
      if (request !== requestNumber.current) return;
      setClips(fetchedClips);
      setCounts(fetchedCounts);
      setHasPassphrase(hasPass);
      setVaultUnlocked(unlocked);
      setBlacklist(fetchedBlacklist);
      setIsPaused(paused);
    } catch (err) {
      console.error("Failed to fetch clips:", err);
    }
  }, [activeFolder, searchQuery, filters]);

  useEffect(() => {
    refreshData();
  }, [refreshData]);

  useEffect(() => {
    const unlistenAdded = listen<number>("clip-added", () => {
      refreshData();
    });
    const unlistenUpdated = listen("clips-updated", () => {
      refreshData();
    });
    const unlistenLock = listen("vault-locked", () => {
      ++requestNumber.current;
      setVaultUnlocked(false);
      setQrClip(null);
      setPopupState(null);
      setShowVaultModal(false);
      setPanel(null);
      setSearchQuery("");
      setClips([]);
      void refreshData();
    });
    const unlistenMonitoring = listen<boolean>("monitoring-changed", (e) => {
      setIsPaused(e.payload);
      setNotice(e.payload?"Capture paused. New copies will not be recorded.":"Capture active. New copies will be recorded.");
    });
    return () => {
      unlistenAdded.then((unlisten) => unlisten());
      unlistenUpdated.then((unlisten) => unlisten());
      unlistenLock.then(unlisten => unlisten());
      unlistenMonitoring.then((unlisten) => unlisten());
    };
  }, [refreshData]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase()==="h") {e.preventDefault();setHelp(true);return;}
      if (document.querySelector("dialog[open]")) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "f") {
        e.preventDefault();
        searchInputRef.current?.focus();
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPopupState({ mode: "create" });
      } else if (e.key === "Escape") {
        setPanel(null);
        setPicks(null);
        setPopupState(null);
        setShowSettingsModal(false);
        setShowVaultModal(false);
        setQrClip(null);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const handleSelectFolder = (folder: SmartFolderId) => {
    setActiveFolder(folder);
    if (folder === "vault" && !vaultUnlocked) {
      setShowVaultModal(true);
    }
  };

  const handleCopy = async (content: string, id?: number) => {
    await invoke("copy_clip", { id: id ?? null, content });
  };

  const [reading,setReading]=useState(false);
  async function readPreview(id:number){
    setReading(true);
    try{
      const text=await invoke<string>("extract_text",{id});
      await handleCopy(text,id);
      setNotice("Image text copied.");
    }catch(e){setNotice(String(e));}
    finally{setReading(false);}
  }

  async function copyPreview(clip: ClipItem) {
    try {
      if (clip.clip_type === "image") {
        await invoke("copy_image", {id:clip.id});
      } else if(clip.clip_type === "file") {
        await invoke("copy_file_clip",{id:clip.id});
      } else {
        await handleCopy(clip.content, clip.id);
      }
      setCopiedId(clip.id);
      setTimeout(() => setCopiedId(undefined), 1500);
    } catch (error) { setNotice(String(error)); }
  }

  const handleSetSelfDestruct = async (
    id: number,
    burnAfterPaste: boolean,
    ttlSeconds: number | null,
  ) => {
    await invoke("set_self_destruct", { id, burnAfterPaste, ttlSeconds });
    refreshData();
  };

  const handleAddBlacklistApp = async (appName: string) => {
    const updated = await invoke<string[]>("add_blacklist_app", { appName });
    setBlacklist(updated);
  };

  const handleRemoveBlacklistApp = async (appName: string) => {
    const updated = await invoke<string[]>("remove_blacklist_app", { appName });
    setBlacklist(updated);
  };

  const handleTogglePin = async (id: number) => {
    await invoke("toggle_pin", { id });
    refreshData();
  };

  const handleDelete = async (id: number) => {
    await invoke("delete_clip", { id });
    updateQueue(queueRef.current.filter(item => item.id !== id));
    refreshData();
  };

  const handleMoveToVault = async (id: number) => {
    if (!vaultUnlocked) {
      setShowVaultModal(true);
      setNotice("Unlock the vault, then select Move to Private Vault again.");
      return;
    }
    await invoke("move_to_vault", { id });
    updateQueue(queueRef.current.filter(item => item.id !== id));
    refreshData();
  };

  const handleClearHistory = async () => {
    await invoke("clear_history");
    refreshData();
  };

  const handleCreateClip = async (content: string, isVault: boolean, pin:boolean) => {
    const item=await invoke<ClipItem>("add_manual_clip", { content, isVault });
    if(pin && !item.is_vault && !item.is_pinned) await invoke("toggle_pin",{id:item.id});
    refreshData();
  };

  const handleSetupPassphrase = async (passphrase: string) => {
    await invoke("setup_vault_passphrase", { passphrase });
    await refreshData();
  };

  const handleUnlockVault = async (passphrase: string): Promise<boolean> => {
    const ok = await invoke<boolean>("unlock_vault", { passphrase });
    if (ok) {
      await refreshData();
    }
    return ok;
  };

  const handleLockVault = async () => {
    await invoke("lock_vault");
    await refreshData();
  };

  return (
    <div className="workspace flex h-screen w-screen overflow-hidden bg-[#0F1117] text-slate-100">
      {/* Fixed Left Sidebar */}
      <Sidebar
        autoDestruct={autoDestruct}
        onAutoDestruct={()=>invoke("set_vault_auto_destruct",{enabled:!autoDestruct}).then(()=>{setAutoDestruct(!autoDestruct);setNotice(!autoDestruct?"Vault Auto-Destruct on for new captures.":"Vault Auto-Destruct off. New vault captures will be kept.")}).catch(e=>setNotice(String(e)))}
        onHelp={()=>setHelp(true)}
        activeFolder={activeFolder}
        counts={counts}
        isVaultUnlocked={vaultUnlocked}
        isPaused={isPaused}
        onTogglePause={() => invoke<boolean>("toggle_monitoring").then(setIsPaused).catch(e => setNotice(String(e)))}
        onSelectFolder={handleSelectFolder}
        onClearHistory={handleClearHistory}
        onOpenSettings={() => setShowSettingsModal(true)}
      />

      {/* Main Content Area */}
      <div className="flex flex-1 flex-col overflow-hidden">
        <header className="topbar">

          <label data-tour="search" className="lookup"><Search/><input ref={searchInputRef} value={searchQuery} onChange={e=>setSearchQuery(e.target.value)} aria-label="Search history" placeholder="Search clips"/>
            {searchQuery ? <button aria-label="Clear search" onClick={()=>setSearchQuery("")}><X/></button> : <kbd>Ctrl F</kbd>}
          </label>
          <div data-tour="layout" className="layout-switch" data-layout={layout} aria-label="History layout">{(["grid","list"] as const).map(mode=><button key={mode} title={mode+" view"} aria-label={mode+" view"} aria-pressed={layout===mode}
            onClick={()=>{setLayout(mode);localStorage.setItem("library-layout",mode);}}>{mode==="grid"?<Grid2X2/>:<Rows3/>}</button>)}</div>
          <button className="theme-control" aria-label="Switch theme" title="Switch light and dark mode" onClick={()=>{
            const next = theme === "dark" ? "light" : "dark";
            document.documentElement.dataset.theme = next;
            localStorage.setItem("theme",next);
            setTheme(next);
          }}>{theme==="dark"?<Sun/>:<Moon/>}</button>
          <button className="primary-button" onClick={()=>setPopupState({mode:"create"})}><Plus/>New clip</button>
        </header>
        <div className="workspace-tools">
          <h1>{FOLDER_TITLES[activeFolder]}</h1>
          {activeFolder==="vault" && <button onClick={vaultUnlocked?handleLockVault:()=>setShowVaultModal(true)}>
            {vaultUnlocked ? <Lock/> : <LockOpen/>}{vaultUnlocked?"Lock":"Unlock"}</button>}
          {activeFolder!=="vault" && <button aria-pressed={!!picks} onClick={()=>setPicks(picks?null:[])}>{picks?"Cancel":"Select"}</button>}
          <span data-tour="cleaner" className="clean-badge" title="Common URL tracking parameters are removed automatically from captured links">URL Cleaner on</span>
          <button aria-pressed={panel==="filters"} onClick={()=>setPanel(panel==="filters"?null:"filters")}><SlidersHorizontal/>Filters{Object.values(filters).some(Boolean) && <i className="filter-dot"/>}</button>
          <button data-tour="chain" title="Toggle Chain Mode (Ctrl+Shift+Q)" aria-pressed={stack} onClick={()=>invoke("set_stack_mode",{enabled:!stack}).catch(e=>setNotice(String(e)))}><ListOrdered/>{stack?"Chain on":"Chain Paste"}</button>
          <button aria-pressed={panel==="queue"} onClick={()=>setPanel(panel==="queue"?null:"queue")}><ListOrdered/>Queue{queue.length>0 && <b>{queue.length}</b>}</button>
          <button data-tour="backup" aria-pressed={panel==="backup"} onClick={()=>setPanel(panel==="backup"?null:"backup")}><Archive/>Backup</button>

        </div>
        {picks && <section className="tools-panel"><div className="toolbar"><strong>{chosen.length} selected · One line break between clips</strong>
          <button onClick={()=>setPicks(eligible.map(c=>c.id))}>Select all text</button>
          <button disabled={!chosen.length} onClick={merge}>Merge &amp; copy</button></div></section>}
        {panel === "backup" && <BackupPanel close={() => setPanel(null)} />}
        {panel === "filters" && <section className="tools-panel filter-row" aria-label="History filters">
          <label>Type<select value={filters.kind} onChange={e => setFilters({...filters,kind:e.target.value})}>
            <option value="">All types</option>{["text","email","url","code","image","file","color","secret"].map(t => <option key={t}>{t}</option>)}</select></label>
          <label>Copied on<input type="date" value={filters.day} onChange={e => setFilters({...filters,day:e.target.value})}/></label>
          <label>Source app<input placeholder="e.g. firefox" value={filters.source} onChange={e => setFilters({...filters,source:e.target.value})}/></label>
          <button onClick={() => setFilters({kind:"",day:"",source:""})}>Reset</button>
        </section>}
        {panel === "queue" && <section className="tools-panel" aria-label="Paste queue">
          <div className="toolbar"><strong>Paste queue</strong><kbd>{stack?"Ctrl + Shift + V":"Ctrl + Alt + V"}</kbd>
            <button aria-pressed={stack} onClick={()=>invoke("set_stack_mode",{enabled:!stack}).catch(e=>setNotice(String(e)))}>{stack?"Stop stack":"Start stack"}</button>
            <button disabled={!queue.length} onClick={()=>updateQueue([])}>Clear queue</button></div>
          <p>{stack?"Copy text in order, focus a field and press Ctrl + Shift + V once per item. Stop stack to restore Quick Paste.":queue.length ? "Focus the destination and press the shortcut once per clip." : "Use Add to queue on a text clip. Clips paste in the order you add them."}</p>
          <ol>{queue.map((item,i) => <li key={i+"-"+item.id}><span>{i+1}. {item.label}</span><button aria-label={"Remove queue item " + (i+1)} onClick={() => updateQueue(queueRef.current.filter(q => q !== item))}>Remove</button></li>)}</ol>
        </section>}
        {notice && <div role="alert" className="workspace-notice">{notice}<button onClick={() => setNotice("")}>Dismiss</button></div>}
        {/* Folder Header + Clips Grid */}
        <div className="library-body"><main className="library-scroll">
          <div className="history-heading"><span>{searchQuery || Object.values(filters).some(Boolean) ? "Matching clips" : "Recent activity"}</span><i/><span>{clips.length} {clips.length===1?"clip":"clips"}</span></div>
          {activeFolder === "vault" && !vaultUnlocked && hasPassphrase ? (
            <div className="empty-state vault-empty">
              <div className="mb-3 flex h-12 w-12 items-center justify-center rounded-full bg-rose-500/15 text-rose-400">
                <ShieldAlert className="h-6 w-6" />
              </div>
              <h3 className="text-sm font-semibold text-slate-200">
                Private Vault is Locked
              </h3>
              <p className="mt-1 max-w-sm text-xs text-slate-400">
                Your sensitive clips are encrypted with AES-256-GCM. Unlock the
                vault to view or copy them.
              </p>
              <button
                onClick={() => setShowVaultModal(true)}
                className="mt-4 inline-flex items-center gap-1.5 rounded-xl bg-rose-500 px-4 py-2 text-xs font-medium text-white hover:bg-rose-400"
              >
                <LockOpen className="h-3.5 w-3.5" />
                <span>Unlock Private Vault</span>
              </button>
            </div>
          ) : clips.length === 0 ? (
            <div className="empty-state" key={activeFolder}>
              <div className="paper-stack" aria-hidden="true"><i/><i/><div><Clipboard/><span/><span/></div></div>
              <h2>{searchQuery || Object.values(filters).some(Boolean) ? "No matching clips" : activeFolder==="all" ? "Your clipboard starts here" : "No clips in " + FOLDER_TITLES[activeFolder]}</h2>
              <p>{searchQuery || Object.values(filters).some(Boolean) ? "Change your search or clear the filters." : isPaused ? "Resume capture to save the next thing you copy." : "Copy something to see it here."}</p>
              {(searchQuery || Object.values(filters).some(Boolean)) && <button className="quiet-button" onClick={()=>{setSearchQuery("");setFilters({kind:"",day:"",source:""});}}>Clear search and filters</button>}
            </div>
          ) : (
            <div ref={library} key={activeFolder} className={"history-list "+layout}>
              {clips.map((clip) => (
                <ClipCard
                  key={clip.id}
                  pick={picks && clip.clip_type==="text" && !clip.is_vault ? {rank:chosen.findIndex(c=>c.id===clip.id)+1,toggle:()=>togglePick(clip.id)} : undefined}
                  selected={layout==="list" && selected?.id===clip.id}
                  onSelect={()=>{setSelectedId(clip.id);setLayout("list");localStorage.setItem("library-layout","list");}}
                  clip={clip}
                  onQueue={enqueue}
                  queued={queue.some(item => item.id === clip.id)}
                  isVaultUnlocked={vaultUnlocked}
                  onCopy={handleCopy}
                  onTogglePin={handleTogglePin}
                  onSetSelfDestruct={handleSetSelfDestruct}
                  onDelete={handleDelete}
                  onMoveToVault={handleMoveToVault}
                  onShowQr={(c) => setQrClip(c)}
                  onInspect={(c) => setPopupState({ mode: "inspect", clip: c })}
                />
              ))}
            </div>
          )}
        </main>
        {layout==="list" && selected && !selected.is_vault && activeFolder!=="vault" &&
          <section className="inspector" key={selected.id}>
            <h2>{selected.clip_type==="image"?"Image":selected.category} preview</h2>
            <div className="preview-content">
              {selected.clip_type==="file" ? <FilePreview key={selected.id} clip={selected}/> : selected.clip_type==="image" ? <img src={selected.content} alt="Screenshot preview"/> : <pre>{selected.content}</pre>}
            </div>
            <div className="preview-details">{new Date(selected.updated_at).toLocaleString()}</div>
            <div className="preview-actions">
              <button className="primary-button" onClick={()=>copyPreview(selected)}>
                {copiedId===selected.id ? <><Check/>Copied</> : <><Copy/>Copy {selected.clip_type}</>}
              </button>
              {selected.clip_type==="text" && <button className="quiet-button" title="Mask recognizable contacts, IPs and credentials in a copy" onClick={()=>handleCopy(redactContacts(selected.content),selected.id).then(()=>setNotice("Redacted copy ready. Review before sharing.")).catch(e=>setNotice(String(e)))}>Copy redacted</button>}
              {selected.clip_type==="image" && <button disabled={reading} className="quiet-button" onClick={()=>readPreview(selected.id)}>{reading?"Reading…":"Extract Text (OCR)"}</button>}
              {<button className="quiet-button" onClick={()=>setQrClip(selected)}><QrCode/>Share QR</button>}
            </div>
          </section>}
        </div>
        <footer className="statusbar"><span><kbd>Ctrl</kbd><kbd>Shift</kbd><kbd>V</kbd> {stack?"Paste next":"Quick Paste"}</span><span><kbd>Ctrl</kbd><kbd>H</kbd> Help & Guide</span></footer>
      </div>

      {intro && <OnboardingTour close={()=>{localStorage.setItem(INTRO_KEY,"1");setIntro(false)}}/>}
      {help && <HelpGuide close={()=>setHelp(false)} onImage={clip=>{setHelp(false);setClips(current=>current.some(c=>c.id===clip.id)?current:[clip,...current]);setSelectedId(clip.id);setLayout("list");}}/>}
      {/* Modals */}
      {popupState && (
        <QuickPopup
          mode={popupState.mode}
          clip={popupState.clip}
          onClose={() => setPopupState(null)}
          onCreate={handleCreateClip}
          onCopy={handleCopy}
        />
      )}

      {showVaultModal && (
        <VaultModal
          hasPassphrase={hasPassphrase}
          onClose={() => setShowVaultModal(false)}
          onSetupPassphrase={handleSetupPassphrase}
          onUnlock={handleUnlockVault}
        />
      )}

      {showSettingsModal && (
        <SettingsModal
          blacklist={blacklist}
          onClose={() => setShowSettingsModal(false)}
          onAddApp={handleAddBlacklistApp}
          onRemoveApp={handleRemoveBlacklistApp}
        />
      )}

      {qrClip && <QrModal key={qrClip.id} clip={qrClip} onClose={() => setQrClip(null)} />}
    </div>
  );
}

export default App;
