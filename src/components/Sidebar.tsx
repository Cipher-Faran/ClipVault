import React from "react";
import {
  ClipboardList,
  Code2,
  Link2,
  Lock,
  LockOpen,
  Mail,
  Pin,
  Settings,

  Trash2,
} from "lucide-react";
import { FolderCounts, SmartFolderId } from "../types";

interface SidebarProps {
  autoDestruct:boolean;
  onAutoDestruct:()=>void;
  onHelp:()=>void;
  activeFolder: SmartFolderId;
  counts: FolderCounts;
  isVaultUnlocked: boolean;
  isPaused: boolean;
  onTogglePause: () => void;
  onSelectFolder: (folder: SmartFolderId) => void;
  onClearHistory: () => void;
  onOpenSettings: () => void;
}

interface FolderItem {
  id: SmartFolderId;
  label: string;
  icon: React.ComponentType<{ className?: string }>;
  countKey: keyof FolderCounts;
  accent?: string;
}

const FOLDERS: FolderItem[] = [
  { id: "all", label: "All Clips", icon: ClipboardList, countKey: "all" },
  { id: "email", label: "Emails", icon: Mail, countKey: "email", accent: "text-sky-400" },
  { id: "url", label: "Links", icon: Link2, countKey: "url", accent: "text-emerald-400" },
  { id: "code", label: "Code", icon: Code2, countKey: "code", accent: "text-violet-400" },
  { id: "pinned", label: "Pinned", icon: Pin, countKey: "pinned", accent: "text-amber-400" },
];

export function Sidebar({ autoDestruct,onAutoDestruct,onHelp,activeFolder, counts, isVaultUnlocked, isPaused, onSelectFolder, onClearHistory, onOpenSettings, onTogglePause }: SidebarProps) {
  const navigation = React.useRef<HTMLElement>(null);
  React.useLayoutEffect(() => {
    const nav = navigation.current;
    const active = nav?.querySelector<HTMLElement>('[aria-current="page"]');
    if (!nav || !active) return;
    const reposition = () => {
      nav.style.setProperty("--highlight-top", active.offsetTop + "px");
      nav.style.setProperty("--highlight-height", active.offsetHeight + "px");
    };
    reposition();
    const observer = new ResizeObserver(reposition);
    observer.observe(nav);
    observer.observe(active);
    return () => observer.disconnect();
  }, [activeFolder]);
  const vaultIcon = isVaultUnlocked ? LockOpen : Lock;
  const sections: { title: string; items: FolderItem[] }[] = [
    { title: "Workspace", items: [FOLDERS[0], FOLDERS[4], {id:"vault", label:"Private Vault", countKey:"vault", icon:vaultIcon}] },
    { title: "Collections", items: [FOLDERS[2], FOLDERS[1], FOLDERS[3]] },
  ];
  return <aside className="rail">
    <div className="wordmark"><img src="/zyphclip.png" width="36" height="36" alt=""/>ZyphClip</div>
    <nav ref={navigation} aria-label="Library navigation">{sections.map(section => <section key={section.title}>
      <h2>{section.title}</h2>{section.items.map(({id,label,icon:Icon,countKey}) =>
        <button data-tour={id==="vault"?"vault":undefined} key={id} aria-current={activeFolder===id ? "page" : undefined} onClick={() => onSelectFolder(id)}>
          <Icon/><span>{label}</span><small>{counts[countKey]}</small>
        </button>)}</section>)}</nav>
    <div className="rail-bottom">
      <button data-tour="help" onClick={onHelp} title="Help & Guide (Ctrl+H)"><span aria-hidden="true">?</span>Help & Guide</button>
      <button onClick={onOpenSettings}><Settings/>Privacy settings</button>
      <button onClick={onClearHistory}><Trash2/>Clear unpinned</button>
      <button data-tour="auto" className="capture" aria-pressed={autoDestruct} onClick={onAutoDestruct} title="Apply a 60-second timer to newly captured vault text"><span>Vault Auto-Destruct</span><b>{autoDestruct?"On":"Off"}</b></button>
      <button data-tour="capture" className="capture" aria-pressed={isPaused} title="Toggle capture (Ctrl+Alt+I)" onClick={onTogglePause}>
        <i/><span>{isPaused ? "Capture paused" : "Capture active"}</span><span className="switch"/>
      </button>
    </div>
  </aside>;
}
