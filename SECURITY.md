# Security and privacy

## Report a problem

Contact the repository owner, Cipher-Faran, privately with the affected version, Windows version, expected behavior and steps using synthetic data. For a sensitive report, arrange a private channel with the owner before sharing details. Exclude credentials, real clipboard content, backups, QR tokens and database files from issues and screenshots.

## Data boundaries

- On Windows, the app uses the ZyphClip application data folder in the existing per-user Windows profile. Ordinary history, file paths, metadata and saved screenshots use local storage. Vault encryption covers private text. Starting with 0.1.2 on Windows, newly captured and restored screenshot files and their database thumbnails use current-user DPAPI. The vault locks when the main window closes to the tray. Earlier unencrypted screenshots and previews are not automatically migrated. PNGs explicitly saved to Downloads are ordinary image files. Other processes running as the same Windows user can access that user’s data.
- Automatic classification can miss sensitive content. Pause recording or exclude an application before handling secrets. Closing the window keeps the tray app running.
- A backup uses its own password. Store the password separately. Restore merges clips and skips duplicates and expired entries.
- Screenshot sharing serves a temporary HTTP link on a local interface for two minutes. Use a trusted network. Close the QR panel, lock the vault or quit ZyphClip to stop serving new requests early. Files already downloaded remain on the receiving device.
- Removing a history entry can leave previously saved images, backups or external clipboard copies on disk. Review these separately when removing sensitive information.

- OCR uses the Windows engine locally. Text and Wi-Fi QR codes expose their contents to anyone who can scan them.
- Burn after paste checks the Windows paste keys only while a marked copy is pending. After detection it attempts to clear the unchanged clipboard. Clipboard history, synced devices, other programs, exported files and backups can retain copies.
- Redaction uses pattern matching. Review the copied result before sending it anywhere.
