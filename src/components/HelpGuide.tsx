import {useEffect,useState} from "react";
import {invoke} from "@tauri-apps/api/core";
import {Sheet} from "./Sheet";
import type {ClipItem} from "../types";
const steps=[
 ["Welcome to ZyphClip","Copy text or files to add them to your local library. Choose list view for a side preview. Pause capture in the sidebar when you need privacy."],
 ["Private Vault & Master PIN","Open Private Vault to create or enter your master passphrase. Lock it when finished. Recognized code stays in Code, even when it contains credentials."],
 ["Timers & Vault Auto-Destruct","Vault Auto-Destruct in the sidebar applies a 60-second timer to newly captured vault text. Turn it off to keep those clips. Existing countdowns keep running until you change them in clip actions. Expiry and Burn after paste are available in each card's actions."],
 ["Document live preview","Select an image or file card to open the side preview. Supported files must be accessible and under 20 MB. PDF shows its first page, DOCX shows text and Excel shows up to 200 rows and 30 columns."],
 ["Chain Paste","Ctrl + Shift + Q toggles Chain Mode. Copy text, files or screenshots in order, focus a target field and press Ctrl + Shift + V once per item. Chain Mode places sensitive text in normal history and the queue too. Excluded applications and paused capture remain excluded."],
 ["Offline OCR","Select a screenshot, then Extract Text (OCR). Recognized text is copied locally using installed Windows OCR languages."],
 ["URL Cleaner & Redactor","Common tracking fields are removed from captured HTTP links. Tracking removed identifies changed links. Copy redacted masks recognizable contacts, IPs and credentials. Review results before sharing."],
 ["QR Code Bridge","Choose QR on a text, screenshot or file card. Text QR works offline. Documents and images use a two-minute HTTP link on your trusted local network. Keep the panel open while the phone downloads."],
 ["Snippets, transforms & backup","Pin reusable replies, Select multiple clips to Merge & copy, or open clip actions for JSON, plain text and case tools. Backup exports a password-protected archive. You can reopen this guide with Ctrl + H."]
];
export function HelpGuide({close,onImage}:{close:()=>void;onImage:(clip:ClipItem)=>void}){
 const [step,setStep]=useState(0);const [tour,setTour]=useState(true);
 const [images,setImages]=useState<ClipItem[]>([]);const [error,setError]=useState("");
 useEffect(()=>{let active=true;invoke<ClipItem[]>("get_screenshots").then(items=>{if(active)setImages(items)}).catch(e=>{if(active)setError(String(e))});return()=>{active=false}},[]);
 return <Sheet className="help-sheet" label="Help & Guide" close={close}><div className="help-guide">
 <header><h2 tabIndex={-1} data-initial-focus>Help & Guide</h2><button onClick={close} aria-label="Close Help">Close</button></header>
 {tour?<section className="tour" aria-live="polite"><small>Step {step+1} of {steps.length}</small><h3>{steps[step][0]}</h3><p>{steps[step][1]}</p><nav><button disabled={!step} onClick={()=>setStep(step-1)}>Previous</button><button onClick={close}>Skip Tour</button><button onClick={()=>step===steps.length-1?setTour(false):setStep(step+1)}>{step===steps.length-1?"Finish":"Next"}</button></nav></section>:<button onClick={()=>{setStep(0);setTour(true)}}>Restart walkthrough</button>}
 <h3>Captured screenshots</h3><p>Your local screenshots. Select one to open its preview and OCR tools.</p>
 {error&&<p role="alert">{error}</p>}{!images.length&&!error&&<p>No screenshots captured yet. Copy an image to add one.</p>}
 <div className="help-gallery">{images.map(clip=><button key={clip.id} onClick={()=>onImage(clip)}><img loading="lazy" src={clip.content} alt="Captured screenshot"/><small>{new Date(clip.updated_at).toLocaleString()}</small></button>)}</div>
 </div></Sheet>
}
