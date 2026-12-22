import {useEffect,useLayoutEffect,useRef,useState} from "react";
import {createPortal} from "react-dom";
export const INTRO_KEY="zyphclip-intro-seen";
const steps=[
 ["search","Your clipboard library","Copied items appear here. Search your history, then select a card to inspect it."],
 ["vault","Private Vault","Set up your master passphrase here to protect private text. Lock the vault when you finish."],
 ["auto","Vault timers","Choose whether new vault captures expire after 60 seconds. Individual expiry and Burn after paste live in card actions."],
 ["capture","Capture status","Pause or resume clipboard recording here. Ctrl + Alt + I works from other apps too."],
 ["layout","Preview, OCR and QR","Select a card to open its side preview. Screenshots offer offline OCR. File and image cards offer QR sharing on your local network."],
 ["chain","Paste in order","Ctrl + Shift + Q toggles Chain Mode. Copy your items, then press Ctrl + Shift + V once per destination field. Sensitive text also enters normal history in this mode."],
 ["cleaner","Clean and transform","URL Cleaner removes common tracking parameters. Text cards also offer Redact and Transform tools."],
 ["backup","Save your history","Create a password-protected backup and restore it from this panel."],
 ["help","Help whenever you need it","Open Help & Guide with Ctrl + H for feature instructions and your screenshot gallery. This automatic introduction appears only once."]
];
export function OnboardingTour({close}:{close:()=>void}){
 const dialog=useRef<HTMLDialogElement>(null);const panel=useRef<HTMLDivElement>(null);
 const [step,setStep]=useState(0);const [box,setBox]=useState({x:16,y:16,w:100,h:40});
 const [pos,setPos]=useState({x:16,y:80,w:330,h:240});
 useEffect(()=>{localStorage.setItem(INTRO_KEY,"1");dialog.current?.showModal();return()=>dialog.current?.close()},[]);
 useLayoutEffect(()=>{
  const target=document.querySelector<HTMLElement>('[data-tour="'+steps[step][0]+'"]');
  const update=()=>{
   const r=target?.getBoundingClientRect();const vw=window.innerWidth,vh=window.innerHeight;
   const x=Math.max(8,Math.min(vw-16,r?.left??16)),y=Math.max(8,Math.min(vh-16,r?.top??16));
   const w=Math.max(8,Math.min(r?.width??100,vw-x-8)),h=Math.max(8,Math.min(r?.height??40,vh-y-8));
   const pw=Math.min(350,vw-32),ph=Math.min(panel.current?.offsetHeight||260,vh-32);
   let px=x+w+22,py=Math.max(16,Math.min(y,vh-ph-16));
   if(px+pw>vw-16){px=Math.max(16,Math.min(x,vw-pw-16));py=y+h+22;if(py+ph>vh-16)py=Math.max(16,y-ph-22);}
   setBox({x,y,w,h});setPos({x:px,y:py,w:pw,h:ph});
  };
  update();const observer=new ResizeObserver(update);if(target)observer.observe(target);if(panel.current)observer.observe(panel.current);
  window.addEventListener("resize",update);window.addEventListener("scroll",update,true);
  const frame=requestAnimationFrame(update);
  return()=>{cancelAnimationFrame(frame);observer.disconnect();window.removeEventListener("resize",update);window.removeEventListener("scroll",update,true)};
 },[step]);
 const tx=box.x+box.w/2,ty=box.y+box.h/2;
 const sx=Math.max(pos.x,Math.min(tx,pos.x+pos.w)),sy=ty<pos.y?pos.y:ty>pos.y+pos.h?pos.y+pos.h:Math.max(pos.y,Math.min(ty,pos.y+pos.h));
 return createPortal(<dialog ref={dialog} className="onboarding-overlay" aria-label="Welcome to ZyphClip" onCancel={e=>{e.preventDefault();close()}}>
 <div className="tour-spotlight" style={{left:box.x-4,top:box.y-4,width:box.w+8,height:box.h+8}}/>
 <svg className="tour-arrow" aria-hidden="true"><defs><marker id="intro-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M 0 0 L 10 5 L 0 10 z" fill="currentColor"/></marker></defs><path d={'M '+sx+' '+sy+' L '+tx+' '+ty} fill="none" stroke="currentColor" strokeWidth="2" markerEnd="url(#intro-arrow)"/></svg>
 <div className="intro-card" ref={panel} style={{left:pos.x,top:pos.y,width:pos.w}}>
 <div aria-live="polite"><small>{step+1} / {steps.length}</small><h2>{steps[step][1]}</h2><p>{steps[step][2]}</p></div>
 <nav><button disabled={step===0} onClick={()=>setStep(step-1)}>Previous</button><button onClick={close}>Skip intro</button><button autoFocus onClick={()=>step===steps.length-1?close():setStep(step+1)}>{step===steps.length-1?"Finish":"Next"}</button></nav>
 </div></dialog>,document.body);
}
