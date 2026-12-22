use crate::classifier;
use crate::crypto;
use crate::db::{ClipItem, Database, FolderCounts};
use crate::watcher;
use arboard::{Clipboard, ImageData};
use std::borrow::Cow;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

pub struct AppState {
    pub db: Arc<Database>,
    pub vault_passphrase: Mutex<Option<String>>,
    pub skip_next_hash: Mutex<Option<String>>,
    pub copy_generation: AtomicU32,
    pub resume_at: AtomicU32,
    pub sharing: Arc<AtomicU32>,
    pub stack: AtomicBool,
    pub pending: Mutex<Option<(u32, Vec<i64>)>>,
    pub is_paused: AtomicBool,
}

impl AppState {
    pub fn new(db: Database) -> Self {
        Self {
            db: Arc::new(db),
            vault_passphrase: Mutex::new(None),
            skip_next_hash: Mutex::new(None),
            copy_generation: AtomicU32::new(0),
            resume_at: AtomicU32::new(watcher::clipboard_sequence()),
            sharing: Arc::new(AtomicU32::new(0)),
            stack: AtomicBool::new(false),
            pending: Mutex::new(None),
            is_paused: AtomicBool::new(false),
        }
    }
}

#[tauri::command]
pub fn get_clips(
    folder: Option<String>,
    search: Option<String>,
    filters: Option<crate::db::SearchFilters>,
    state: State<'_, AppState>,
) -> Result<Vec<ClipItem>, String> {
    let pass = state
        .vault_passphrase
        .lock()
        .map_err(|e| e.to_string())?
        .clone();
    state.db.get_clips(
        folder.as_deref(),
        search.as_deref(),
        pass.as_deref(),
        filters.as_ref(),
    )
}

#[tauri::command]
pub fn get_folder_counts(state: State<'_, AppState>) -> Result<FolderCounts, String> {
    state.db.get_counts()
}

#[tauri::command]
pub fn set_stack_mode(enabled: bool, state: State<'_, AppState>, app: AppHandle) {
    state.stack.store(enabled, Ordering::SeqCst);
    let _ = app.emit("stack-changed", enabled);
}

#[tauri::command]
pub fn copy_clip(
    id: Option<i64>,
    ids: Option<Vec<i64>>,
    content: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), String> {
    let cleaned = classifier::clean_link(&content);
    if cleaned != content {
        let _ = app.emit("url-cleaned", ());
    }
    let content = cleaned;
    let hash = crypto::hash_content(&content);
    let expected = hash.clone();
    {
        let mut skip = state.skip_next_hash.lock().map_err(|e| e.to_string())?;
        *skip = Some(hash);
    }

    let mut clipboard =
        Clipboard::new().map_err(|e| format!("Failed to access system clipboard: {e}"))?;
    clipboard
        .set_text(content)
        .map_err(|e| format!("Failed to write to clipboard: {e}"))?;

    drop(clipboard);
    watcher::arm(
        &state,
        id.into_iter().chain(ids.unwrap_or_default()),
        watcher::clipboard_sequence(),
    );
    let generation = state
        .copy_generation
        .fetch_add(1, Ordering::SeqCst)
        .wrapping_add(1);
    let monitor = app.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(350));
        let state = monitor.state::<AppState>();
        if state.is_paused.load(Ordering::Relaxed)
            || state.copy_generation.load(Ordering::SeqCst) != generation
        {
            return;
        }
        if let Ok(mut clipboard) = Clipboard::new() {
            if let Ok(text) = clipboard.get_text() {
                if !text.is_empty() && crypto::hash_content(&text) != expected {
                    let _ = monitor.emit("clipboard-replaced", ());
                    if let Some(win) = monitor.get_webview_window("main") {
                        let _ = win
                            .request_user_attention(Some(tauri::UserAttentionType::Informational));
                    }
                }
            }
        }
    });

    Ok(())
}

#[tauri::command]
pub fn toggle_pin(id: i64, state: State<'_, AppState>) -> Result<bool, String> {
    state.db.toggle_pin(id)
}

#[tauri::command]
pub fn set_self_destruct(
    id: i64,
    burn_after_paste: bool,
    ttl_seconds: Option<i64>,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<ClipItem, String> {
    let item = state
        .db
        .set_self_destruct(id, burn_after_paste, ttl_seconds)?;
    if burn_after_paste {
        let seq = watcher::clipboard_sequence();
        if let Ok(mut cb) = Clipboard::new() {
            let hash = cb
                .get_text()
                .map(|t| crypto::hash_content(&classifier::clean_link(&t)))
                .or_else(|_| cb.get_image().map(|i| crypto::hash_bytes(&i.bytes)));
            if let Ok(h) = hash {
                if state.db.burns(id, Some(&h))? {
                    watcher::arm(&state, [id], seq);
                }
            }
        }
    }
    let _ = app.emit("clips-updated", ());
    Ok(item)
}

#[tauri::command]
pub fn delete_clip(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    if let Some(deleted_hash) = state.db.delete_clip(id)? {
        if let Ok(mut clipboard) = Clipboard::new() {
            if let Ok(current_text) = clipboard.get_text() {
                if crypto::hash_content(&current_text) == deleted_hash {
                    let _ = clipboard.clear();
                }
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub fn clear_history(state: State<'_, AppState>) -> Result<usize, String> {
    state.db.clear_non_pinned()
}

#[tauri::command]
pub fn add_manual_clip(
    content: String,
    is_vault: Option<bool>,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<ClipItem, String> {
    let content = classifier::clean_link(content.trim());
    let trimmed = content.trim();
    if trimmed.is_empty() {
        return Err("Clip content cannot be empty".to_string());
    }

    let classified = classifier::classify(trimmed);
    let pass = state
        .vault_passphrase
        .lock()
        .map_err(|e| e.to_string())?
        .clone();

    let route_to_vault = is_vault.unwrap_or(false) || classified.is_secret;

    let item = state.db.insert_or_bump_clip(
        trimmed,
        &classified.category,
        &classified.tags,
        route_to_vault,
        pass.as_deref(),
    )?;

    let _ = app.emit("clip-added", item.id);
    Ok(item)
}

#[tauri::command]
pub fn has_vault_passphrase(state: State<'_, AppState>) -> Result<bool, String> {
    state.db.has_vault_passphrase()
}

#[tauri::command]
pub fn is_vault_unlocked(state: State<'_, AppState>) -> Result<bool, String> {
    let pass = state.vault_passphrase.lock().map_err(|e| e.to_string())?;
    Ok(pass.is_some())
}

#[tauri::command]
pub fn setup_vault_passphrase(
    passphrase: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if passphrase.trim().len() < 4 {
        return Err("Master PIN must be at least 4 characters".to_string());
    }
    state.db.set_vault_passphrase(&passphrase)?;
    let mut guard = state.vault_passphrase.lock().map_err(|e| e.to_string())?;
    *guard = Some(passphrase);
    Ok(())
}

#[tauri::command]
pub fn unlock_vault(passphrase: String, state: State<'_, AppState>) -> Result<bool, String> {
    let valid = state.db.verify_vault_passphrase(&passphrase)?;
    if valid {
        let mut guard = state.vault_passphrase.lock().map_err(|e| e.to_string())?;
        *guard = Some(passphrase);
    }
    Ok(valid)
}

#[tauri::command]
pub fn lock_vault(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.vault_passphrase.lock().map_err(|e| e.to_string())?;
    *guard = None;
    state.sharing.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
pub fn move_to_vault(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let pass = state
        .vault_passphrase
        .lock()
        .map_err(|e| e.to_string())?
        .clone();
    state.db.move_to_vault(id, pass.as_deref())
}

#[tauri::command]
pub fn get_blacklist(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    state.db.get_blacklist()
}

#[tauri::command]
pub fn add_blacklist_app(
    app_name: String,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    state.db.add_blacklist_app(&app_name)
}

#[tauri::command]
pub fn remove_blacklist_app(
    app_name: String,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    state.db.remove_blacklist_app(&app_name)
}

#[tauri::command]
pub fn get_active_app_name() -> String {
    watcher::get_active_app_descriptor()
}

#[tauri::command]
pub async fn paste_clip(
    id: Option<i64>,
    content: String,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), String> {
    let expected = crypto::hash_content(&classifier::clean_link(&content));
    let file = id.and_then(|id| state.db.preview_path(id).ok());
    if let Some(path) = file.as_ref() {
        if !Path::new(path).exists() {
            return Err("File moved or removed".into());
        }
        watcher::copy_file(path)?;
    } else {
        copy_clip(None, None, content, state.clone(), app.clone())?;
    }
    let seq = watcher::clipboard_sequence();

    if let Some(win) = app.get_webview_window("quick-paste") {
        let _ = win.hide();
    }

    // Give the OS a brief moment to restore focus to the previously active window
    tauri::async_runtime::spawn_blocking(move || {
        thread::sleep(Duration::from_millis(85));
        if file.is_some() {
            if watcher::clipboard_sequence() != seq {
                return Err("Clipboard changed before paste".into());
            }
            return watcher::simulate_paste();
        }
        let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;
        if crypto::hash_content(&clipboard.get_text().map_err(|e| e.to_string())?) != expected {
            return Err("Clipboard changed before paste. Please try again.".to_string());
        }
        drop(clipboard);
        watcher::simulate_paste()
    })
    .await
    .map_err(|e| e.to_string())??;
    if let Some(id) = id {
        if state.db.burns(id, None)? {
            watcher::finish_burn(app, seq, vec![id]);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn hide_quick_paste(app: AppHandle) {
    if let Some(win) = app.get_webview_window("quick-paste") {
        let _ = win.hide();
    }
}

#[tauri::command]
pub fn is_monitoring_paused(state: State<'_, AppState>) -> bool {
    state.is_paused.load(Ordering::Relaxed)
}

#[tauri::command]
pub fn toggle_monitoring(state: State<'_, AppState>, app: AppHandle) -> bool {
    state
        .resume_at
        .store(watcher::clipboard_sequence(), Ordering::SeqCst);
    let next = !state.is_paused.fetch_xor(true, Ordering::SeqCst);
    let _ = app.emit("monitoring-changed", next);
    next
}

fn screenshot_bytes(app: &AppHandle, id: i64) -> Result<Vec<u8>, String> {
    let state = app.state::<AppState>();
    let unlocked = state
        .vault_passphrase
        .lock()
        .map_err(|e| e.to_string())?
        .is_some();
    let file_path = state.db.screenshot_path(id, unlocked)?;
    let images = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("images");
    crate::screenshots::load(&images, Path::new(&file_path))
}

#[tauri::command]
pub fn copy_image(id: i64, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let img = image::load_from_memory(&screenshot_bytes(&app, id)?)
        .map_err(|e| format!("Failed to open image: {e}"))?
        .to_rgba8();
    let (width, height) = img.dimensions();
    let bytes = img.into_raw();
    let hash = crypto::hash_bytes(&bytes);

    {
        let mut skip = state.skip_next_hash.lock().map_err(|e| e.to_string())?;
        *skip = Some(hash);
    }

    let mut clipboard =
        Clipboard::new().map_err(|e| format!("Failed to access system clipboard: {e}"))?;
    clipboard
        .set_image(ImageData {
            width: width as usize,
            height: height as usize,
            bytes: Cow::Owned(bytes),
        })
        .map_err(|e| format!("Failed to write image to clipboard: {e}"))?;

    watcher::arm(&state, [id], watcher::clipboard_sequence());
    Ok(())
}

#[tauri::command]
pub fn save_image_png(id: i64, app: AppHandle) -> Result<String, String> {
    let downloads = app
        .path()
        .download_dir()
        .unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&downloads).map_err(|e| e.to_string())?;

    let ts = chrono::Utc::now().format("%Y%m%d-%H%M%S-%f");
    let dest = downloads.join(format!("ZyphClip-{ts}.png"));
    let bytes = screenshot_bytes(&app, id)?;
    use std::io::Write;
    std::fs::File::create_new(&dest)
        .and_then(|mut f| f.write_all(&bytes))
        .map_err(|e| format!("Failed to save PNG: {e}"))?;
    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
pub fn reveal_in_folder(path: String) -> Result<(), String> {
    let target = Path::new(&path);
    if !target.exists() {
        return Err("File no longer exists on disk".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .args(["/select,", &path])
            .spawn()
            .map_err(|e| format!("Failed to open Explorer: {e}"))?;
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .args(["-R", &path])
            .spawn()
            .map_err(|e| format!("Failed to open Finder: {e}"))?;
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Some(parent) = target.parent() {
            Command::new("xdg-open")
                .arg(parent)
                .spawn()
                .map_err(|e| format!("Failed to open folder: {e}"))?;
        }
    }

    Ok(())
}

#[tauri::command]
pub async fn paste_queue_item(
    id: i64,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<(), String> {
    if !cfg!(windows) {
        return Err("Direct paste currently requires Windows".into());
    }
    if state.db.queue_kind(id)? == "image" {
        copy_image(id, app.clone(), state.clone())?;
        let seq = watcher::clipboard_sequence();
        tauri::async_runtime::spawn_blocking(move || {
            if seq != watcher::clipboard_sequence() {
                return Err("Clipboard changed before paste".into());
            }
            watcher::simulate_paste()
        })
        .await
        .map_err(|e| e.to_string())??;
        if state.db.burns(id, None)? {
            watcher::finish_burn(app, seq, vec![id]);
        }
        return Ok(());
    }
    let content = state.db.queue_text(id)?;
    paste_clip(Some(id), content, state, app).await
}

#[tauri::command]
pub fn export_history(
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<Vec<crate::db::ArchiveEntry>, String> {
    let pass = state.vault_passphrase.lock().map_err(|e| e.to_string())?;
    state.db.archive(
        pass.as_deref(),
        &app.path()
            .app_data_dir()
            .map_err(|e| e.to_string())?
            .join("images"),
    )
}

#[tauri::command]
pub fn restore_history(
    entries: Vec<crate::db::ArchiveEntry>,
    state: State<'_, AppState>,
    app: AppHandle,
) -> Result<usize, String> {
    let pass = state.vault_passphrase.lock().map_err(|e| e.to_string())?;
    let count = state.db.restore(
        entries,
        pass.as_deref(),
        &app.path()
            .app_data_dir()
            .map_err(|e| e.to_string())?
            .join("images"),
    )?;
    let _ = app.emit("clips-updated", ());
    Ok(count)
}

#[tauri::command]
pub fn save_backup(request: tauri::ipc::Request<'_>, app: AppHandle) -> Result<String, String> {
    use std::io::Write;
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err("Invalid backup".into());
    };
    if !bytes.starts_with(b"\x43\x4c\x49\x50\x56\x41\x55\x4c\x54\x31") {
        return Err("Invalid backup header".into());
    }
    let folder = app.path().download_dir().map_err(|e| e.to_string())?;
    let name = format!(
        "ZyphClip-{}.cvbackup",
        chrono::Local::now().format("%Y%m%d-%H%M%S-%f")
    );
    let path = folder.join(name);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| e.to_string())?;
    if let Err(error) = file.write_all(bytes).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(&path);
        return Err(error.to_string());
    }
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn stop_sharing(state: State<'_, AppState>) {
    state.sharing.fetch_add(1, Ordering::SeqCst);
}

#[tauri::command]
pub fn share_image(id: i64, app: AppHandle) -> Result<String, String> {
    use rand::RngCore;
    use std::io::{Read, Write};
    use std::net::{TcpListener, UdpSocket};
    let sharing = app.state::<AppState>().sharing.clone();
    let generation = sharing.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
    let file_path = app.state::<AppState>().db.preview_path(id).ok();
    let extension = file_path
        .as_ref()
        .and_then(|p| Path::new(p).extension())
        .and_then(|e| e.to_str())
        .filter(|e| e.len() < 12 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or("bin")
        .to_ascii_lowercase();
    let bytes = if let Some(path) = file_path.as_ref() {
        let file = std::fs::File::open(path).map_err(|_| "File moved or inaccessible")?;
        if !file.metadata().map_err(|e| e.to_string())?.is_file() {
            return Err("Cannot share a folder".into());
        }
        let mut data = Vec::new();
        file.take(20 * 1024 * 1024 + 1)
            .read_to_end(&mut data)
            .map_err(|e| e.to_string())?;
        if data.len() > 20 * 1024 * 1024 {
            return Err("Share files up to 20 MB".into());
        }
        data
    } else {
        screenshot_bytes(&app, id)?
    };
    let download_name = if file_path.is_some() {
        format!("ZyphClip.{extension}")
    } else {
        "ZyphClip.png".into()
    };
    let landing = if file_path.is_some() {
        format!("<!doctype html><meta name=viewport content='width=device-width'><title>ZyphClip</title><h1>Shared file</h1><p>Save this file to your device.</p><a download href='{download_name}'>Download {download_name}</a>").into_bytes()
    } else {
        include_bytes!("phone.html").to_vec()
    };
    let route = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    route.connect("192.0.2.1:80").map_err(|e| e.to_string())?;
    let ip = route.local_addr().map_err(|e| e.to_string())?.ip();
    if !matches!(ip,std::net::IpAddr::V4(addr) if addr.is_private()) {
        return Err("Connect to a private Wi-Fi network before sharing".into());
    }
    let listener = TcpListener::bind((ip, 0)).map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let mut random = [0u8; 24];
    rand::rngs::OsRng.fill_bytes(&mut random);
    let token: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let url = format!("http://{ip}:{port}/{token}/");
    thread::spawn(move || {
        let start = std::time::Instant::now();
        let active = || {
            sharing.load(Ordering::SeqCst) == generation
                && start.elapsed() < Duration::from_secs(120)
        };
        while active() {
            if let Ok((mut stream, _)) = listener.accept() {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                let mut request = [0u8; 4096];
                let mut used = 0;
                while used < request.len() && active() {
                    let Ok(n) = stream.read(&mut request[used..]) else {
                        break;
                    };
                    if n == 0 {
                        break;
                    }
                    used += n;
                    if request[..used].windows(4).any(|pair| pair == b"\r\n\r\n") {
                        break;
                    }
                }
                if !active()
                    || (if file_path.is_some() {
                        app.state::<AppState>().db.preview_path(id)
                    } else {
                        app.state::<AppState>().db.screenshot_path(id, true)
                    })
                    .is_err()
                {
                    break;
                }
                let request = String::from_utf8_lossy(&request[..used]);
                let mut parts = request.lines().next().unwrap_or("").split_whitespace();
                let method = parts.next().unwrap_or("");
                let target = parts.next().unwrap_or("");
                let page = format!("/{token}/");
                let image = format!("{page}{download_name}");
                let (status, kind, body) = if !matches!(method, "GET" | "HEAD") {
                    ("405 Method Not Allowed", "text/plain", &[][..])
                } else if target == page {
                    ("200 OK", "text/html; charset=utf-8", landing.as_slice())
                } else if target == image {
                    (
                        "200 OK",
                        if file_path.is_some() {
                            "application/octet-stream"
                        } else {
                            "image/png"
                        },
                        bytes.as_slice(),
                    )
                } else {
                    ("404 Not Found", "text/plain", &[][..])
                };
                let disposition = if file_path.is_some() && target == image {
                    format!("Content-Disposition: attachment; filename=\"{download_name}\"\r\n")
                } else {
                    String::new()
                };
                let header = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\n{disposition}Content-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nContent-Security-Policy: default-src 'none'; img-src 'self'; style-src 'unsafe-inline'; frame-ancestors 'none'\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                if stream.write_all(header.as_bytes()).is_ok() && method == "GET" {
                    let _ = stream.write_all(body);
                }
            }
            thread::sleep(Duration::from_millis(60));
        }
    });
    Ok(url)
}

#[tauri::command]
pub async fn extract_text(id: i64, app: AppHandle) -> Result<String, String> {
    let bytes = screenshot_bytes(&app, id)?;
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(move || {
            use windows::Win32::System::WinRT::{
                RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize,
            };
            unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.map_err(|e| e.to_string())?;
            let result = recognize_image(&bytes);
            unsafe { RoUninitialize() };
            result
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[cfg(not(windows))]
    Err("OCR requires Windows".into())
}

#[cfg(windows)]
fn recognize_image(bytes: &[u8]) -> Result<String, String> {
    use windows::{
        Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
        Media::Ocr::OcrEngine,
        Storage::Streams::DataWriter,
    };
    let image = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|_| "Install an OCR language in Windows language settings.")?;
    let limit = OcrEngine::MaxImageDimension().map_err(|e| e.to_string())?;
    let gray = if image.width().max(image.height()) > limit {
        image.thumbnail(limit, limit).into_luma8()
    } else {
        image.into_luma8()
    };
    let recognize = || -> windows::core::Result<String> {
        let writer = DataWriter::new()?;
        writer.WriteBytes(gray.as_raw())?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
            &writer.DetachBuffer()?,
            BitmapPixelFormat::Gray8,
            gray.width() as i32,
            gray.height() as i32,
        )?;
        let result = engine.RecognizeAsync(&bitmap)?.join()?;
        let mut lines = Vec::new();
        for line in result.Lines()? {
            lines.push(line.Text()?.to_string());
        }
        Ok(lines.join("\n"))
    };
    let text = recognize().map_err(|e| e.to_string())?;
    if text.trim().is_empty() {
        return Err("No readable text found".into());
    }
    Ok(text)
}

#[cfg(windows)]
#[test]
#[ignore = "Needs Windows OCR and a sample image containing SAMPLE TEXT"]
fn local_ocr() {
    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize};
    let input = std::fs::read(std::env::var("ZYPHCLIP_OCR_SAMPLE").unwrap()).unwrap();
    unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.unwrap();
    let result = recognize_image(&input);
    unsafe { RoUninitialize() };
    assert!(result.unwrap().to_uppercase().contains("SAMPLE TEXT"));
}

#[tauri::command]
pub async fn preview_file(id: i64, app: AppHandle) -> Result<Vec<u8>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        use std::io::Read;
        let path = app.state::<AppState>().db.preview_path(id)?;
        let file = std::fs::File::open(path).map_err(|_| "File moved, removed or inaccessible")?;
        if !file.metadata().map_err(|e| e.to_string())?.is_file() {
            return Err("Folder preview is unavailable".into());
        }
        let limit = 20 * 1024 * 1024;
        let mut bytes = Vec::new();
        file.take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > limit {
            return Err("Preview supports files up to 20 MB".into());
        }
        Ok(bytes)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn copy_file_clip(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    let path = state.db.preview_path(id)?;
    if !Path::new(&path).exists() {
        return Err("File moved or removed".into());
    }
    watcher::copy_file(&path)?;
    watcher::arm(&state, [id], watcher::clipboard_sequence());
    Ok(())
}

#[tauri::command]
pub fn get_vault_auto_destruct(state: State<'_, AppState>) -> Result<bool, String> {
    state.db.auto_destruct()
}
#[tauri::command]
pub fn set_vault_auto_destruct(enabled: bool, state: State<'_, AppState>) -> Result<(), String> {
    state.db.set_auto_destruct(enabled)
}
#[tauri::command]
pub fn get_stack_mode(state: State<'_, AppState>) -> bool {
    state.stack.load(Ordering::SeqCst)
}

#[tauri::command]
pub fn get_screenshots(state: State<'_, AppState>) -> Result<Vec<ClipItem>, String> {
    state.db.screenshots()
}
