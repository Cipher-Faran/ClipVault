<div align="center">
  <img src="public/zyphclip.png" width="72" height="72" alt="ZyphClip Windows clipboard manager icon" />

  <h1>ZyphClip for Windows</h1>

  <p><strong>A fast, privacy-first Windows clipboard manager with an encrypted vault, offline PDF/Word/Excel previews, OCR, QR generator, and tracking-link cleaner.</strong></p>

  <p>Built with <strong>Tauri v2, Rust, SQLite, React, and TypeScript</strong> — zero cloud sync, zero telemetry, and a small native footprint via WebView2.</p>

  <p>
    <a href="https://github.com/Cipher-Faran/ZyphClip/releases/latest"><img src="https://img.shields.io/github/v/release/Cipher-Faran/ZyphClip?style=flat-square&logo=github&label=release" alt="Latest Release" /></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6?style=flat-square&logo=windows&logoColor=white" alt="Platform Windows x64" />
    <img src="https://img.shields.io/badge/built%20with-Tauri%20v2%20%2B%20Rust-24C8D8?style=flat-square&logo=tauri&logoColor=white" alt="Built with Tauri v2 and Rust" />
    <img src="https://img.shields.io/github/repo-size/Cipher-Faran/ZyphClip?style=flat-square&label=repo%20size" alt="Repository Size" />
    <img src="https://img.shields.io/badge/storage-100%25%20local%20SQLite-2EA043?style=flat-square" alt="100% Local SQLite Storage" />
  </p>

  <p>
    <a href="https://github.com/Cipher-Faran/ZyphClip/releases/download/v1.0.2/ZyphClip_1.0.2_x64-setup.exe"><strong>Download Installer (.exe)</strong></a> ·
    <a href="https://github.com/Cipher-Faran/ZyphClip/releases/download/v1.0.2/ZyphClip_1.0.2_x64-portable.zip"><strong>Portable (.zip)</strong></a> ·
    <a href="#why-zyphclip">Why ZyphClip?</a> ·
    <a href="#keyboard-shortcuts">Shortcuts</a> ·
    <a href="#frequently-asked-questions">FAQ</a> ·
    <a href="FEATURES.md">All Features</a>
  </p>
</div>

---

## Quick Download & Installation

Latest stable build: **[ZyphClip v1.0.2 for Windows x64](https://github.com/Cipher-Faran/ZyphClip/releases/tag/v1.0.2)**

| Package | Direct Download | Notes |
| :--- | :--- | :--- |
| **Setup Installer** | [ZyphClip_1.0.2_x64-setup.exe](https://github.com/Cipher-Faran/ZyphClip/releases/download/v1.0.2/ZyphClip_1.0.2_x64-setup.exe) | Recommended for daily use (4.09 MB) |
| **Portable Archive** | [ZyphClip_1.0.2_x64-portable.zip](https://github.com/Cipher-Faran/ZyphClip/releases/download/v1.0.2/ZyphClip_1.0.2_x64-portable.zip) | Extract all files and run `zyphclip.exe` (5.17 MB) |
| **Checksums** | [SHA256SUMS.txt](https://github.com/Cipher-Faran/ZyphClip/releases/download/v1.0.2/SHA256SUMS.txt) | SHA-256 verification file |

1. Run the installer or extract the portable ZIP (keep the included DLL beside `zyphclip.exe`). Both use the **Microsoft Edge WebView2** runtime included on Windows 10/11.
2. Copy any text, URL, color hex, screenshot, or file to populate **All Clips**.
3. Press **`Ctrl + Shift + V`** inside any app to open Quick Paste (or paste the next queued item in Stack mode).
4. Closing the window keeps ZyphClip running in the **system tray**; choose **Quit** from the tray menu to exit completely.

```powershell
# Verify downloaded installer/archive integrity in PowerShell
Get-FileHash .\ZyphClip*.* -Algorithm SHA256
```

> **Windows SmartScreen notice:** Release binaries are currently unsigned, so SmartScreen may display an unrecognized-app prompt. Always verify the hash against `SHA256SUMS.txt`. See [Microsoft SmartScreen documentation](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation).

---

## Why ZyphClip?

A factual side-by-side comparison of **ZyphClip** against Windows' built-in clipboard history and established open-source Windows clipboard managers:

| Feature | ZyphClip (v1.0.2) | Windows `Win + V` | Ditto | CopyQ |
| :--- | :---: | :---: | :---: | :---: |
| **Desktop Stack** | Tauri v2 + Rust + WebView2 | Built into OS | Native C++ (MFC) | Qt (C++) |
| **100% Local Storage** | SQLite + Windows DPAPI images | Optional cloud sync | Local SQLite | Local files |
| **Offline Image OCR** | Built-in (Windows OCR) | No | No | Via external plugin |
| **Offline File Previews (PDF, DOCX, XLS/XLSX, CSV)** | Built-in (up to 20 MB) | No | No | Basic text/image |
| **Passphrase Vault + 60s Auto-Destruct** | Built-in | No | No | Partial (encryption plugin) |
| **Burn-After-Paste Clips** | Built-in | No | No | No |
| **Auto-Strip URL Tracking Params (`utm_*`, `gclid`, `fbclid`)** | Built-in | No | No | Manual script |
| **Copy Redacted (emails, phones, IPs, keys)** | Built-in | No | No | Manual script |
| **QR Code Generator (Text, WPA Wi-Fi, 2-min LAN File/Image)** | Built-in | No | No | No |
| **Paste Stack / Chain Mode (FIFO queue)** | Built-in (`Ctrl + Shift + Q`) | No | No | Scripting/commands |
| **Multi-Clip Merge & Copy** | Built-in | No | Basic | Built-in |
| **Clipboard Replacement / Hijack Alerts** | Built-in | No | No | No |
| **Encrypted Backup & Restore** | Built-in (history + images) | No | Manual DB copy | Export/import |
| **Cross-Platform** | Windows x64 | Windows only | Windows only | Windows, macOS, Linux |

---

## Feature Highlights

| Task | How to do it |
| :--- | :--- |
| **Extract text from a screenshot** | Select the image clip and click **Extract Text (OCR)** |
| **Preview copied documents** | Switch to list view and select a `.pdf`, `.docx`, `.xls`/`.xlsx`, `.csv`, image, or text file (up to 20 MB) |
| **Fill multiple form fields in sequence** | Open **Paste queue → Start stack**, copy each value in order, then press `Ctrl + Shift + V` per field |
| **Combine several text clips** | Use **Select → Merge & copy** to join them with line breaks |
| **Share Wi-Fi or transfer a file to phone** | Open **Share QR** for text/WPA Wi-Fi codes, or **Share for 2 minutes** for a temporary LAN HTTP download |
| **Strip tracking junk from URLs** | Automatic on captured and copied HTTP links (`utm_*`, `si`, `gclid`, `fbclid`) |
| **Redact sensitive snippets before sharing** | Click **Copy redacted** to mask emails, phone numbers, IPs, and common API key patterns |
| **Transform text inline** | Pretty-print JSON, encode/decode Base64, clean plain text, or change case |

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + Shift + V` | Paste next item when **Stack / Chain Mode** is active; otherwise open **Quick Paste** |
| `Ctrl + Shift + Q` | Toggle **Chain Mode** (queues text, copied files, and screenshots) |
| `Ctrl + Alt + I` | Pause or resume clipboard capture |
| `Ctrl + Alt + V` | Paste the next queued text clip into the active window |
| `Ctrl + F` | Focus history search |
| `Ctrl + K` | Create a new clip or pinned quick snippet |
| `Ctrl + H` | Open the built-in **Help & Guide** walkthrough |

---

## Privacy, Security & Data Storage

- **Offline-first architecture:** All captured text, links, colors, screenshots, and file references live locally inside your Windows user profile. No account or external server is required.
- **Protected screenshots:** Starting with `0.1.2`, newly captured and restored screenshots and thumbnails use Windows account protection.
- **Private Vault & self-destruct timers:** Lock sensitive entries behind a master passphrase, enable a persistent 60-second **Vault Auto-Destruct** timer for new vault captures, or use **Burn after paste** for one-time entries.
- **Clipboard replacement warnings:** Detects rapid unexpected clipboard replacements and cross-app changes without intervening user input.
- **Password-protected backups:** Export and restore your history and saved screenshots as an encrypted archive in Downloads.

Full details: [SECURITY.md](SECURITY.md).

---

## Frequently Asked Questions

### Is ZyphClip completely offline and private?
Yes. ZyphClip stores your clipboard history and screenshots locally in your Windows user profile without cloud sync or telemetry. OCR runs locally using Windows OCR language packs, and LAN QR sharing sends files directly over your own trusted Wi-Fi network for up to two minutes.

### How lightweight is ZyphClip on RAM and disk?
Because ZyphClip is built with **Tauri v2 and Rust** instead of bundling Chromium/Electron, the installer is only **~4.1 MB** and reuses Windows' existing Edge WebView2 runtime. SQLite keeps history indexing fast even as your library grows.

### How does the self-destruct Private Vault work?
You protect sensitive text with a master passphrase. Enabling **Vault Auto-Destruct** applies a **60-second expiration timer** to new vault captures. **Burn after paste** removes a clip on Quick Paste, queue paste, or detected `Ctrl + V` / `Shift + Insert` presses. (Mouse-menu pastes and custom shortcuts cannot always be detected.)

### Does ZyphClip remove URL tracking parameters automatically?
Yes. Captured HTTP links and links copied from history automatically strip common tracking fields such as `utm_*`, `si`, `gclid`, and `fbclid`. The capture listener does not overwrite the source application's active clipboard.

### Can ZyphClip preview Office and PDF files without opening them?
Yes. In list view, selecting a copied file opens a local side preview supporting images (`JPG`, `PNG`, `GIF`, `WebP`, `BMP`), the first PDF page, Word `.docx` text, Excel `.xls`/`.xlsx` worksheets (up to 200 rows × 30 columns), CSV, and plain text files up to **20 MB**.

### Can ZyphClip read text from screenshots offline?
Yes. Select any captured image and choose **Extract Text (OCR)**. It uses Windows' built-in OCR engine and whatever OCR languages are installed on your PC—no API key or internet connection needed.

### How does ZyphClip compare to Ditto and CopyQ?
Ditto is a lightweight C++ Windows clipboard tool focused on classic text/image history, and CopyQ is a cross-platform Qt tool known for scripting. ZyphClip focuses specifically on modern Windows productivity out of the box—bundling offline OCR, PDF/DOCX/XLSX previews, a passphrase vault with auto-destruct timers, URL tracking cleanup, redaction, and LAN QR sharing without plugins or scripts.

### Which operating systems are supported?
The distributed release targets **Windows 10/11 (x64)** because direct paste, source-app detection, file capture, and OCR rely on native Win32 APIs and WebView2.

---

## Troubleshooting

| Symptom | What to check |
| :--- | :--- |
| **A shortcut does nothing** | Quit any duplicate running instance and check if another app registered the same hotkey. |
| **A clip is missing** | Check capture status (`Ctrl + Alt + I`), active filters, excluded apps, and vault lock state. |
| **Phone cannot open QR link** | Confirm the 2-minute session is active, both devices share the same Wi-Fi network, and AP isolation is off. |
| **Restore asks for a PIN** | Unlock or initialize the destination Private Vault before importing private entries (separate from the backup password). |

---

## Build from Source

Prerequisites: **Node.js**, **npm**, **Rust toolchain**, and [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
git clone https://github.com/Cipher-Faran/ZyphClip.git
cd ZyphClip
npm ci
npm run tauri dev
```

Run build and test suites:

```sh
npm run build
node --test tests/redact.test.mjs tests/components.test.mjs
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

- `src/` — React 19, TypeScript, Tailwind CSS v4 UI
- `src-tauri/src/` — Rust / Tauri v2 backend (Win32 capture, SQLite, OCR, vault, LAN QR server)
- `tests/` — Unit tests for redaction and UI components

---

## Contributing & Security

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md) for guidelines and reporting.
