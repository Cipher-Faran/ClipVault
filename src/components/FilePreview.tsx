import {useEffect,useRef,useState} from "react";
import {invoke} from "@tauri-apps/api/core";
import type {ClipItem} from "../types";
export function FilePreview({clip}:{clip:ClipItem}){
 const [status,setStatus]=useState("Loading preview�");
 const [text,setText]=useState(""); const [image,setImage]=useState("");
 const [sheets,setSheets]=useState<{name:string;rows:string[][]}[]>([]);
 const [sheet,setSheet]=useState(0); const canvas=useRef<HTMLCanvasElement>(null);
 useEffect(()=>{
  let cancelled=false; let url=""; let destroy:(()=>void)|undefined;
  async function load(){try{
   const meta=JSON.parse(clip.metadata||"{}");
   const ext=String(meta.extension || String(meta.file_path || clip.content).split(".").pop() || "").toLowerCase();
   const supported=["pdf","docx","xlsx","xls","csv","txt","md","json","log","xml","jpg","jpeg","png","gif","webp","bmp"];
   if(!supported.includes(ext)){setStatus("No built-in preview for this format. Use Reveal in folder from clip actions.");return;}
   const bytes=new Uint8Array(await invoke<number[]>("preview_file",{id:clip.id}));
   if(cancelled)return;
   if(["jpg","jpeg","png","gif","webp","bmp"].includes(ext)){
    url=URL.createObjectURL(new Blob([bytes],{type:"image/"+(ext==="jpg"?"jpeg":ext)})); setImage(url);
   }else if(ext==="pdf"){
    const pdf=await import("pdfjs-dist");
    pdf.GlobalWorkerOptions.workerSrc=new URL("pdfjs-dist/build/pdf.worker.min.mjs",import.meta.url).href;
    const task=pdf.getDocument({data:bytes});destroy=()=>{void task.destroy()};
    const doc=await task.promise; const page=await doc.getPage(1);
    if(cancelled)return;
    const viewport=page.getViewport({scale:1}); const c=canvas.current!;
    c.width=viewport.width;c.height=viewport.height;
    await page.render({canvas:c,viewport}).promise;
    if(!cancelled)setStatus("Page 1 of "+doc.numPages);return;
   }else if(ext==="docx"){
    const mammoth=await import("mammoth");
    const result=await mammoth.extractRawText({arrayBuffer:bytes.buffer});
    if(!cancelled)setText(result.value);
   }else if(["xlsx","xls","csv"].includes(ext)){
    const x=await import("xlsx");const book=x.read(bytes,{type:"array",sheetRows:201,cellFormula:false});
    const data=book.SheetNames.map(name=>({name,rows:x.utils.sheet_to_json<string[]>(book.Sheets[name],{header:1,raw:false,defval:""}).slice(0,200).map(row=>row.slice(0,30))}));
    if(!cancelled)setSheets(data);
   }else{if(!cancelled)setText(new TextDecoder().decode(bytes).slice(0,200000));}
   if(!cancelled)setStatus("");
  }catch(e){if(!cancelled)setStatus("Preview unavailable. "+String(e));}}
  void load();return()=>{cancelled=true;if(url)URL.revokeObjectURL(url);destroy?.()};
 },[clip.id]);
 return <div className="file-preview"><p role="status">{status}</p>
 {image&&<img src={image} alt="File preview"/>}
 <canvas ref={canvas} style={{display:status.startsWith("Page ")?"block":"none",maxWidth:"100%"}}/>
 {text&&<pre>{text}</pre>}
 {!!sheets.length&&<><select aria-label="Worksheet" value={sheet} onChange={e=>setSheet(Number(e.target.value))}>{sheets.map((s,i)=><option key={i} value={i}>{s.name}</option>)}</select><p>Up to 200 rows and 30 columns</p><div style={{overflow:"auto"}}><table><tbody>{sheets[sheet]?.rows.map((row,i)=><tr key={i}>{row.map((cell,j)=><td key={j}>{cell}</td>)}</tr>)}</tbody></table></div></>}
 </div>;
}

