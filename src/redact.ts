const mask = "[REDACTED]";

export function redactContacts(text: string) {
  return text
    .replace(/(\bbearer\s+)[^\s"',;]+/gi, "$1"+mask)
    .replace(/(\b(?:x[-_])?(?:api[-_ ]?key|access[-_ ]?token|client[-_ ]?secret|auth[-_ ]?token|password|token)\b["']?\s*[:=]\s*)("[^"\r\n]*"|'[^'\r\n]*'|[^\s,;&}]+)/gi,
      (_, prefix:string, value:string) => prefix + (value.startsWith('"') ? '"'+mask+'"' : mask))
    .replace(/\b(?:sk-(?:live-|test-)?|sk_(?:live|test)_|gh[pousr]_|github_pat_|AKIA|AIza|xox[baprs]-)[a-z0-9_-]{8,}/gi,mask)
    .replace(/(?<![\w.%+-])[\w.%+-]+@[\w.-]+\.[a-z]{2,}/gi,mask)
    .replace(/\b(?:(?:25[0-5]|2[0-4]\d|1?\d?\d)\.){3}(?:25[0-5]|2[0-4]\d|1?\d?\d)\b/g,mask)
    .replace(/(?<![\w:])[a-f0-9:]{2,39}(?![\w:])/gi, candidate => {
      if (!candidate.includes(":")) return candidate;
      try { new URL("http://["+candidate+"]/"); return mask; } catch { return candidate; }
    })
    .replace(/(?<!\w)\+?\(?\d(?:[ ().-]*\d){6,14}(?!\w)/g,mask);
}
