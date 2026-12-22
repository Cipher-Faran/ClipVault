import { useEffect, useRef, type ReactNode } from "react";

export function Sheet({ label, close, children, className = "" }: {label: string; close: () => void; children: ReactNode; className?:string}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const dialog = ref.current;
    dialog?.showModal();
    dialog?.querySelector<HTMLElement>("[data-initial-focus]")?.focus({preventScroll:true});
    if(dialog){dialog.scrollTop=0;dialog.scrollLeft=0;}
    return () => dialog?.close();
  }, []);
  return <dialog ref={ref} className={"sheet "+className} aria-label={label}
    onCancel={e => { e.preventDefault(); close(); }}
    onClick={e => { if (e.target === e.currentTarget) close(); }}>
    {children}
  </dialog>;
}
