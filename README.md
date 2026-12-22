<img src="public/zyphclip.png" width="64" alt="ZyphClip icon">

# ZyphClip for Windows

ZyphClip is a local clipboard manager built with Tauri, Rust, SQLite, React and TypeScript. The Windows desktop app captures text, links, colors, screenshots and file paths. Search the library, pin a clip, or paste from history without switching windows.

[Download the latest release](https://github.com/Cipher-Faran/ZyphClip/releases/latest) · [Release notes](CHANGELOG.md) · [Report a bug](https://github.com/Cipher-Faran/ZyphClip/issues/new/choose)

## Highlights

| Task | Where to start |
| --- | --- |
| Read a screenshot | Select the image and choose **Extract Text (OCR)** |
| Fill several fields | **Paste queue → Start stack**, then copy each value |
| Share a selection | **Select → Merge & copy** |
| Reuse a reply | **New clip → Pin as quick snippet** |
| Share a Wi-Fi password | Open **Share QR** and enter the network name |

## Windows download

Open [Releases](https://github.com/Cipher-Faran/ZyphClip/releases) to download the public Windows build. Download the Windows x64 setup executable and run it. A SHA-256 checksum accompanies the installer.

1. Choose the x64 setup file to install ZyphClip, or extract the entire portable ZIP and run `zyphclip.exe` from the extracted folder. Keep the included DLL beside it. Both use the Microsoft Edge WebView2 runtime.
2. Copy a short sentence. Open **All Clips** and select it to see the preview.
3. Press **Ctrl + Shift + V** from a text editor, select the clip and press **Enter**.
4. Closing the main window keeps capture running in the system tray. Choose **Quit** in the tray menu to exit.

To verify a downloaded executable in PowerShell, run `Get-FileHash .\ZyphClip*.* -Algorithm SHA256` from your download folder. Compare the result for that filename with `SHA256SUMS.txt` on the same release.

The cyan and yellow icon is the Tauri framework mark included with the project template.

Use the sun or moon in the toolbar to switch themes. List view opens a preview beside your history. Grid view keeps more clips visible at once.

## Where your screenshots live

Development, portable and installed builds share the same history when you launch them under the same Windows account. The app retains the existing Windows application data folder. A different Windows profile starts with its own data.

Starting with 0.1.2, newly captured and restored screenshots and previews use Windows account protection. Earlier PNG files and previews remain readable in their original format. A person using your signed-in Windows account can still see your history. See [Security](SECURITY.md) for details.

Before switching versions, quit the older copy from the system tray. Use **Backup** in the current version to transfer history between accounts.

## Screenshot transfer

Select an image and choose **Share QR**, then **Share for 2 minutes**. Scan the code with a phone on the same trusted Wi-Fi network. The phone browser shows the image and a **Save PNG** link. Keep the QR panel open. Anyone who has the link and network access can fetch the image over HTTP during the session. Close the panel or choose **Stop sharing** to revoke the link early. Starting a new session replaces the previous link.

## Shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl + Shift + V | Paste next when Stack is on. Otherwise open Quick Paste. Use the arrows to select a clip and Enter to paste. |
| Ctrl + Alt + I | Pause or resume capture. The sidebar shows Capture paused. |
| Ctrl + Alt + V | Paste the next queued text clip into the focused Windows application. |
| Ctrl + F | Focus history search. |
| Ctrl + K | Create a clip manually. |

## Working with history

- Recopying a captured item updates its timestamp and preserves its pin. Filter by content type, local copy date or source application. Windows records the source when available. Earlier clips may have no source.
- Choose **Add to queue** on text clips in the order you want to paste them. Use **Paste queue** to review or remove entries.
- **Paste queue → Start stack** adds captured non-vault text in copy order, including repeats. Press **Ctrl + Shift + V** once per field. Stop the stack to restore Quick Paste. Clear the queue to discard remaining entries.
- Use **Select** to pick text cards in order, then **Merge & copy** to separate them with line breaks. **New clip → Pin as quick snippet** keeps a template at the top.
- On an image, open **… → Extract Text (OCR)**. Windows reads the full image locally using an installed OCR language. Pause video and copy a frame as an image first.
- Use the QR icon for text or links. For WPA Wi-Fi, choose **Use clip as Wi-Fi password** and enter the exact network name.
- Captured HTTP links and links copied from history drop common tracking fields including utm_*, si, gclid and fbclid. Review links that depend on those parameters. The capture process leaves the source app’s clipboard unchanged.
- **Copy redacted** replaces recognizable email addresses, phone numbers, IPs and common key formats with [REDACTED]. Review the output before sharing.  The original stays in history.
- **Private Vault** uses a master passphrase. Detected private text is skipped while the vault is locked. Timed clips show a countdown. Burn after paste removes the record on Quick Paste, queue paste or detected Ctrl + V / Shift + Insert on Windows. Keyboard detection cannot confirm whether a field accepted the paste. Mouse menus and custom shortcuts may go undetected.
- **Backup** saves a password-protected archive to Downloads. Restore merges entries, skips duplicates and expired clips, and includes saved screenshots. File clips reference their original paths. Unlock the vault for archives containing private clips.
- ZyphClip warns about rapid clipboard replacements after copying. On Windows it also checks for a quick change between source apps without intervening user input. Legitimate clipboard managers can trigger a warning.
- Use a clip's QR action to share short text offline, or its transform menu for JSON, Base64 and case conversion. Configure excluded applications from the sidebar settings.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| A shortcut does nothing | Quit any other running instance and check for another application using the same keys. |
| A clip is missing | Check the capture switch, active filters, app exclusions and vault state. |
| Phone cannot open the preview | Check that the link is fresh, both devices are on the same local network and the network allows devices to reach one another. |
| Restore requires a PIN | Set up or unlock the destination vault before importing private entries. The backup password is separate. |

See [Security and data storage](SECURITY.md) and [Contributing](CONTRIBUTING.md).

## Development

Install Node.js, npm, a Rust toolchain and the [Tauri desktop prerequisites](https://v2.tauri.app/start/prerequisites/) for your platform. Windows direct paste, clipboard source detection and copied-file capture use Win32 APIs.

```sh
npm ci
npm run tauri dev
```

To check the frontend and run the Rust regression suite:

```sh
npm run build
node --test tests/redact.test.mjs tests/components.test.mjs
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

The React interface is in `src/`. Clipboard capture, classification, vault storage and Tauri commands are in `src-tauri/src/`.

## File previews

In list view, select a copied file to preview it beside history. Images, the first PDF page, Word DOCX text, Excel XLS/XLSX worksheets and text files are supported locally. Spreadsheet previews show up to 200 rows and 30 columns. Files must remain accessible and be under 20 MB. Unsupported formats can be located through Reveal in folder. Legacy storage identifiers remain for upgrade compatibility.

## Windows publisher warning

The installer is currently unsigned. Windows SmartScreen may show an unrecognized-app warning. A Defender scan does not establish publisher identity. We do not disable Windows protection. Production signing requires a trusted publisher certificate or managed signing account. See [Microsoft guidance](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation).
