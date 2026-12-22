# ZyphClip features

## Capture and organize

- Capture copied text, links, colors, screenshots and file paths locally.
- Recopying an item updates its time and preserves its pin.
- Search history and filter by date, type and source app.
- Pin useful clips and create pinned reply templates or command snippets.
- Source badges identify the copying app when Windows provides it.
- Exclude apps by name or window keyword in Settings.
- Pause capture from the sidebar or Ctrl + Alt + I.
- Light and dark themes, grid and list layouts, transitions and reduced-motion support.
- Close the window to keep the app in the tray. Quit from the tray to stop it.

## Paste and transform

- Ctrl + Shift + V opens Quick Paste when Stack is off.
- Start Stack in Paste queue, copy values in order, then press Ctrl + Shift + V once per destination field.
- Add individual text clips to the queue and use Ctrl + Alt + V to paste the next item.
- Select multiple text clips and Merge & copy in selection order, separated by line breaks.
- Clean plain text, pretty-print valid JSON, encode or decode Base64 and change case.
- Remove common tracking parameters from captured and copied HTTP links.
- Copy redacted masks recognizable emails, phone numbers, IP addresses and common credentials. Check the result before sharing.

## Images and files

- Extract Text (OCR) reads copied images locally using Windows OCR languages.
- Copy images again, save PNGs, and reveal copied files in their folder.
- In list view, selecting a file opens its side preview.
- Preview JPG, PNG, GIF, WebP and BMP images, the first PDF page, DOCX text, XLS/XLSX worksheets, CSV and common text formats.
- File previews require an accessible original file of up to 20 MB. Spreadsheet views show up to 200 rows and 30 columns. Text previews are limited to 200,000 characters.
- Unsupported formats, folders and legacy Word DOC files do not have a built-in rendered preview.

## Sharing

- Show a QR code for short text and links.
- Turn a password clip into a WPA Wi-Fi QR code by entering its network name.
- Share a screenshot through a temporary local HTTP link for up to two minutes. Both devices must use a trusted local network. Closing the panel stops sharing.
- A QR code exposes its contents to anyone who can scan it.

## Privacy and storage

- A passphrase-protected vault stores private text. Automatic detection may miss sensitive information.
- Optional timers expire history entries.
- Burn after paste handles Quick Paste, queue paste and detected Ctrl + V or Shift + Insert. Mouse paste and custom shortcuts may go undetected. Keyboard detection cannot confirm the destination accepted the paste.
- Windows account protection covers newly stored screenshots and thumbnails. Earlier unprotected images are not automatically migrated.
- Password-protected backup and restore support history and images. Restore merges entries and skips duplicates and expired clips.
- Clipboard replacement alerts flag rapid unexpected changes. Legitimate clipboard tools can also trigger them.
- Deletion cannot erase copies retained in other apps, Windows clipboard history, exported files or backups.

## Requirements and known limits

Windows x64 and Microsoft Edge WebView2 are required for the distributed build. OCR depends on installed Windows OCR languages. File previews are simplified and do not reproduce every Office layout. The executable is unsigned and may trigger SmartScreen. The code retains legacy format bytes and storage identifiers for existing users, independently of displayed branding.

## Help and capture controls

- Ctrl + H or Help & Guide opens a nine-step walkthrough and the captured-screenshot gallery. Use Previous, Next, Finish or Skip Tour.
- Ctrl + Shift + Q toggles Chain Mode. Ctrl + Shift + V pastes the next item while it is active. Text, copied files and screenshots join the queue. Sensitive text also enters normal history in this mode. Capture pause and app exclusions still apply.
- Code-pattern detection takes precedence over automatic sensitive-text detection. Code containing credentials therefore stays outside the vault unless moved there explicitly.
- Vault Auto-Destruct sits above Capture status. It persists between sessions and controls a 60-second timer for new vault captures. Existing timers are not cancelled by switching it off.
- Capture changes show immediate feedback. Cleaned links show Tracking removed, and OCR, Redact, Transform and Queue actions appear directly on cards.
- Document cards support a two-minute local QR download bridge for files up to 20 MB. Keep the sharing panel open until download completes.

## First-launch introduction

A spotlight and arrow introduce important controls on the first launch of this version. Previous, Next, Skip intro and Finish let you control the tour. Its seen flag is saved in the current app profile when it first opens, so it does not automatically reopen on later launches. Clearing app profile data resets this flag. Help & Guide remains available on demand with Ctrl + H.
