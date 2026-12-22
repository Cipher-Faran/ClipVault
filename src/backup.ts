const header = new Uint8Array([67,76,73,80,86,65,85,76,84,49]);
const saltLength = 16;
const ivLength = 12;
const prefixLength = header.length + saltLength + ivLength;

async function backupKey(password: string, salt: Uint8Array<ArrayBuffer>) {
  const key = await crypto.subtle.importKey("raw", new TextEncoder().encode(password), "PBKDF2", false, ["deriveKey"]);
  return crypto.subtle.deriveKey({ name: "PBKDF2", salt, iterations: 600000, hash: "SHA-256" }, key,
    { name: "AES-GCM", length: 256 }, false, ["encrypt", "decrypt"]);
}

export async function sealHistory(entries: unknown[], password: string) {
  const salt = crypto.getRandomValues(new Uint8Array(saltLength));
  const iv = crypto.getRandomValues(new Uint8Array(ivLength));
  const key = await backupKey(password, salt);
  const ciphertext = await crypto.subtle.encrypt({ name: "AES-GCM", iv }, key,
    new TextEncoder().encode(JSON.stringify(entries)));
  return new Blob([header, salt, iv, ciphertext]);
}

export async function openHistory(bytes: ArrayBuffer, password: string): Promise<unknown[]> {
  const data = new Uint8Array(bytes);
  if (data.length < prefixLength + 16 || !header.every((v,i) => data[i] === v))
    throw new Error("Choose a ZyphClip backup file.");
  const salt = data.slice(header.length, header.length + saltLength);
  const iv = data.slice(header.length + saltLength, prefixLength);
  const key = await backupKey(password, salt);
  let plain;
  try {
    plain = await crypto.subtle.decrypt({ name: "AES-GCM", iv }, key, data.subarray(prefixLength));
  } catch {
    throw new Error("Incorrect password or damaged backup.");
  }
  const entries: unknown = JSON.parse(new TextDecoder().decode(plain));
  if (!Array.isArray(entries)) throw new Error("Invalid history archive.");
  return entries;
}
