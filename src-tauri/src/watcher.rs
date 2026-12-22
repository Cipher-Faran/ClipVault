use crate::classifier;
use crate::commands::AppState;
use crate::crypto;
use arboard::Clipboard;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use image::{ImageFormat, RgbaImage, imageops::FilterType};
use std::io::Cursor;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

#[cfg(target_os = "windows")]
mod win_fg {
    use std::ffi::c_void;

    type Hwnd = *mut c_void;
    type Handle = *mut c_void;

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const CF_HDROP: u32 = 15;

    unsafe extern "system" {
        fn GetClipboardSequenceNumber() -> u32;
        fn GetAsyncKeyState(key: i32) -> i16;
        fn GlobalAlloc(flags: u32, bytes: usize) -> Handle;
        fn GlobalFree(memory: Handle) -> Handle;
        fn SetClipboardData(format: u32, memory: Handle) -> Handle;
        fn GetClipboardOwner() -> Hwnd;
        fn GetForegroundWindow() -> Hwnd;
        fn GetWindowTextW(hwnd: Hwnd, lp_string: *mut u16, n_max_count: i32) -> i32;
        fn GetWindowThreadProcessId(hwnd: Hwnd, lpdw_process_id: *mut u32) -> u32;
        fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32)
        -> Handle;
        fn QueryFullProcessImageNameW(
            h_process: Handle,
            dw_flags: u32,
            lp_exe_name: *mut u16,
            lpdw_size: *mut u32,
        ) -> i32;
        fn CloseHandle(h_object: Handle) -> i32;
        fn SendInput(c_inputs: u32, p_inputs: *const Input, cb_size: i32) -> u32;
        fn RegisterClipboardFormatW(lpsz_format: *const u16) -> u32;
        fn IsClipboardFormatAvailable(format: u32) -> i32;
        fn OpenClipboard(hwnd_new_owner: Hwnd) -> i32;
        fn EmptyClipboard() -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(u_format: u32) -> Handle;
        fn GlobalLock(h_mem: Handle) -> *const c_void;
        fn GlobalUnlock(h_mem: Handle) -> i32;
        fn DragQueryFileW(h_drop: Handle, i_file: u32, lpsz_file: *mut u16, cch: u32) -> u32;
    }

    #[repr(C)]
    struct LastInput {
        size: u32,
        tick: u32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetLastInputInfo(info: *mut LastInput) -> i32;
    }

    pub fn last_input() -> Option<u32> {
        let mut info = LastInput {
            size: std::mem::size_of::<LastInput>() as u32,
            tick: 0,
        };
        (unsafe { GetLastInputInfo(&mut info) } != 0).then_some(info.tick)
    }

    const INPUT_KEYBOARD: u32 = 1;
    const KEYEVENTF_KEYUP: u32 = 0x0002;
    const VK_CONTROL: u16 = 0x11;
    const VK_V: u16 = 0x56;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct KeybdInput {
        w_vk: u16,
        w_scan: u16,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    union InputUnion {
        ki: KeybdInput,
        _padding: [u8; 32],
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Input {
        r#type: u32,
        u: InputUnion,
    }

    fn key_input(vk: u16, flags: u32) -> Input {
        Input {
            r#type: INPUT_KEYBOARD,
            u: InputUnion {
                ki: KeybdInput {
                    w_vk: vk,
                    w_scan: 0,
                    dw_flags: flags,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        }
    }

    // Hold the clipboard across the sequence check and clear so newer copies survive.
    pub fn clear_if_current(seq: u32) {
        for _ in 0..8 {
            unsafe {
                if OpenClipboard(std::ptr::null_mut()) != 0 {
                    if seq != 0 && GetClipboardSequenceNumber() == seq {
                        EmptyClipboard();
                    }
                    CloseClipboard();
                    return;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    pub fn paste_pressed() -> bool {
        let down = |vk| unsafe { GetAsyncKeyState(vk) < 0 };
        super::is_paste(down(0x11), down(0x10), down(0x12), down(0x56), down(0x2d))
    }

    pub fn send_ctrl_v() -> Result<(), String> {
        for _ in 0..100 {
            if ![0x10, 0x11, 0x12, 0x56]
                .iter()
                .any(|&vk| unsafe { GetAsyncKeyState(vk) } < 0)
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if [0x10, 0x11, 0x12, 0x56]
            .iter()
            .any(|&vk| unsafe { GetAsyncKeyState(vk) } < 0)
        {
            return Err("Release the shortcut keys and try again".into());
        }
        let inputs = [
            key_input(VK_CONTROL, 0),
            key_input(VK_V, 0),
            key_input(VK_V, KEYEVENTF_KEYUP),
            key_input(VK_CONTROL, KEYEVENTF_KEYUP),
        ];
        let sent = unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                std::mem::size_of::<Input>() as i32,
            )
        };
        if sent == 4 {
            Ok(())
        } else {
            Err("Windows could not deliver the paste".into())
        }
    }

    pub fn sequence() -> u32 {
        unsafe { GetClipboardSequenceNumber() }
    }

    fn to_wide_null(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Checks Windows clipboard privacy formats set by password managers.
    pub fn has_clipboard_privacy_hint() -> bool {
        unsafe {
            let exclude_fmt_name = to_wide_null("ExcludeClipboardContentFromMonitorProcessing");
            let exclude_fmt = RegisterClipboardFormatW(exclude_fmt_name.as_ptr());
            if exclude_fmt != 0 && IsClipboardFormatAvailable(exclude_fmt) != 0 {
                return true;
            }

            let history_fmt_name = to_wide_null("CanIncludeInClipboardHistory");
            let history_fmt = RegisterClipboardFormatW(history_fmt_name.as_ptr());
            if history_fmt != 0 && IsClipboardFormatAvailable(history_fmt) != 0 {
                if OpenClipboard(std::ptr::null_mut()) != 0 {
                    let handle = GetClipboardData(history_fmt);
                    let mut disallowed = false;
                    if !handle.is_null() {
                        let ptr = GlobalLock(handle) as *const u32;
                        if !ptr.is_null() {
                            if *ptr == 0 {
                                disallowed = true;
                            }
                            GlobalUnlock(handle);
                        }
                    }
                    CloseClipboard();
                    if disallowed {
                        return true;
                    }
                }
            }
            false
        }
    }

    /// Extracts copied file paths from Windows CF_HDROP clipboard format.
    pub fn get_clipboard_files() -> Option<Vec<String>> {
        unsafe {
            if IsClipboardFormatAvailable(CF_HDROP) == 0 {
                return None;
            }
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return None;
            }
            let hdrop = GetClipboardData(CF_HDROP);
            if hdrop.is_null() {
                CloseClipboard();
                return None;
            }

            let count = DragQueryFileW(hdrop, 0xFFFF_FFFF, std::ptr::null_mut(), 0);
            let mut paths = Vec::new();
            for i in 0..count {
                let len = DragQueryFileW(hdrop, i, std::ptr::null_mut(), 0);
                if len > 0 {
                    let mut buf = vec![0u16; (len + 1) as usize];
                    let copied = DragQueryFileW(hdrop, i, buf.as_mut_ptr(), len + 1);
                    if copied > 0 {
                        paths.push(String::from_utf16_lossy(&buf[..copied as usize]));
                    }
                }
            }
            CloseClipboard();
            if paths.is_empty() { None } else { Some(paths) }
        }
    }

    pub fn copy_file(path: &str) -> Result<(), String> {
        let data = super::file_drop_bytes(path);
        unsafe {
            let memory = GlobalAlloc(0x42, data.len());
            if memory.is_null() {
                return Err("Could not allocate clipboard data".into());
            }
            let ptr = GlobalLock(memory) as *mut u8;
            if ptr.is_null() {
                GlobalFree(memory);
                return Err("Could not prepare clipboard".into());
            }
            std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, data.len());
            GlobalUnlock(memory);
            let mut opened = false;
            for _ in 0..10 {
                if OpenClipboard(GetForegroundWindow()) != 0 {
                    opened = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            if !opened {
                GlobalFree(memory);
                return Err("Clipboard busy. Try copying again".into());
            }
            if EmptyClipboard() == 0 || SetClipboardData(CF_HDROP, memory).is_null() {
                CloseClipboard();
                GlobalFree(memory);
                return Err("Could not copy file".into());
            }
            CloseClipboard();
        }
        Ok(())
    }

    pub fn descriptor(use_owner: bool) -> String {
        unsafe {
            let owner = if use_owner {
                GetClipboardOwner()
            } else {
                std::ptr::null_mut()
            };
            let hwnd = if owner.is_null() {
                GetForegroundWindow()
            } else {
                owner
            };
            if hwnd.is_null() {
                return String::new();
            }

            let mut title_buf = [0u16; 512];
            let title_len = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
            let title = if title_len > 0 {
                String::from_utf16_lossy(&title_buf[..title_len as usize])
            } else {
                String::new()
            };

            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            let mut exe_name = String::new();

            if pid != 0 {
                let proc_handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
                if !proc_handle.is_null() {
                    let mut path_buf = [0u16; 1024];
                    let mut size = path_buf.len() as u32;
                    if QueryFullProcessImageNameW(proc_handle, 0, path_buf.as_mut_ptr(), &mut size)
                        != 0
                    {
                        let full = String::from_utf16_lossy(&path_buf[..size as usize]);
                        if let Some(file) = std::path::Path::new(&full).file_stem() {
                            exe_name = file.to_string_lossy().to_string();
                        }
                    }
                    CloseHandle(proc_handle);
                }
            }

            match (exe_name.is_empty(), title.is_empty()) {
                (false, false) => format!("{exe_name} - {title}"),
                (false, true) => exe_name,
                (true, false) => title,
                (true, true) => String::new(),
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod win_fg {
    pub fn descriptor(_use_owner: bool) -> String {
        String::new()
    }

    pub fn last_input() -> Option<u32> {
        None
    }

    pub fn send_ctrl_v() -> Result<(), String> {
        Err("Direct paste currently requires Windows".into())
    }

    pub fn has_clipboard_privacy_hint() -> bool {
        false
    }

    pub fn get_clipboard_files() -> Option<Vec<String>> {
        None
    }
}

pub fn clipboard_sequence() -> u32 {
    #[cfg(windows)]
    {
        win_fg::sequence()
    }
    #[cfg(not(windows))]
    {
        0
    }
}

pub fn simulate_paste() -> Result<(), String> {
    win_fg::send_ctrl_v()
}

pub fn get_active_app_descriptor() -> String {
    win_fg::descriptor(false)
}

fn source_name(descriptor: &str) -> &str {
    descriptor
        .split_once(" - ")
        .map_or(descriptor, |(name, _)| name)
}

fn is_blacklisted(descriptor: &str, blacklist: &[String]) -> bool {
    if descriptor.is_empty() {
        return false;
    }
    let lower_desc = descriptor.to_lowercase();
    blacklist
        .iter()
        .any(|entry| !entry.trim().is_empty() && lower_desc.contains(&entry.trim().to_lowercase()))
}

fn save_image_and_thumbnail(
    images_dir: &Path,
    width: usize,
    height: usize,
    bytes: &[u8],
    hash: &str,
) -> Result<(String, String), String> {
    std::fs::create_dir_all(images_dir).map_err(|e| e.to_string())?;

    let safe_name: String = hash
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(20)
        .collect();

    let img = RgbaImage::from_raw(width as u32, height as u32, bytes.to_vec())
        .ok_or_else(|| "Invalid RGBA image dimensions".to_string())?;

    let mut png = Cursor::new(Vec::new());
    img.write_to(&mut png, ImageFormat::Png)
        .map_err(|e| format!("Failed to save PNG: {e}"))?;

    let file_path =
        crate::screenshots::save(images_dir, &format!("clip_{safe_name}"), png.get_ref())?;
    let dyn_img = image::DynamicImage::ImageRgba8(img);
    let thumb = if width > 360 {
        dyn_img.resize(360, 240, FilterType::Triangle)
    } else {
        dyn_img
    };

    let mut buf = Cursor::new(Vec::new());
    thumb
        .write_to(&mut buf, ImageFormat::Png)
        .map_err(|e| format!("Failed to encode thumbnail: {e}"))?;

    let data_url = format!("data:image/png;base64,{}", BASE64.encode(buf.into_inner()));
    Ok((data_url, file_path.to_string_lossy().to_string()))
}

pub fn start_clipboard_watcher(app: AppHandle) {
    #[cfg(windows)]
    {
        let monitor = app.clone();
        thread::spawn(move || {
            loop {
                let state = monitor.state::<AppState>();
                let mut pending = state.pending.lock().unwrap();
                if let Some((seq, _)) = pending.as_ref() {
                    if *seq != clipboard_sequence() {
                        *pending = None;
                    } else if win_fg::paste_pressed() {
                        let (seq, ids) = pending.take().unwrap();
                        finish_burn(monitor.clone(), seq, ids);
                    }
                }
                drop(pending);
                thread::sleep(Duration::from_millis(12));
            }
        });
    }
    thread::spawn(move || {
        let mut clipboard = match Clipboard::new() {
            Ok(cb) => cb,
            Err(err) => {
                eprintln!("[ZyphClip watcher] Failed to open clipboard: {err}");
                return;
            }
        };

        let images_dir = app
            .path()
            .app_data_dir()
            .unwrap_or_else(|_| std::env::temp_dir().join("ZyphClip"))
            .join("images");

        let mut last_hash: Option<String> = clipboard
            .get_text()
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(|s| crypto::hash_content(&s));

        let mut previous_text: Option<(String, String, u32, std::time::Instant)> = None;
        let mut sequence = clipboard_sequence();
        loop {
            thread::sleep(Duration::from_millis(160));

            let state = app.state::<AppState>();
            let current = clipboard_sequence();
            if cfg!(windows) {
                if current == sequence {
                    continue;
                }
                sequence = current;
                last_hash = None;
            }
            if state.is_paused.load(Ordering::Relaxed)
                || (cfg!(windows) && current == state.resume_at.load(Ordering::SeqCst))
            {
                previous_text = None;
                if !cfg!(windows) {
                    last_hash = clipboard.get_text().ok().map(|s| crypto::hash_content(&s));
                }
                continue;
            }

            // 1. Check copied files (CF_HDROP on Windows)
            if let Some(files) = win_fg::get_clipboard_files() {
                previous_text = None;
                let joined = files.join("\n");
                let current_hash = crypto::hash_content(&joined);
                if last_hash.as_deref() != Some(current_hash.as_str()) {
                    last_hash = Some(current_hash.clone());

                    let fg_app = win_fg::descriptor(true);
                    let blocked = state
                        .db
                        .get_blacklist()
                        .map(|b| {
                            is_blacklisted(&fg_app, &b)
                                || is_blacklisted(&get_active_app_descriptor(), &b)
                        })
                        .unwrap_or(false);

                    if !blocked {
                        let first_path = Path::new(&files[0]);
                        let file_name = first_path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| files[0].clone());
                        let extension = first_path
                            .extension()
                            .map(|e| e.to_string_lossy().to_lowercase())
                            .unwrap_or_default();
                        let file_size = std::fs::metadata(first_path).map(|m| m.len()).unwrap_or(0);

                        let meta = serde_json::json!({
                            "file_name": file_name,
                            "file_path": files[0],
                            "file_size": file_size,
                            "extension": extension,
                            "file_count": files.len(),
                            "source_app": source_name(&fg_app),
                        })
                        .to_string();

                        let mut tags = vec!["file".to_string()];
                        if !extension.is_empty() {
                            tags.push(extension);
                        }

                        if let Ok(item) = state.db.insert_or_bump_rich_clip(
                            &files[0],
                            "file",
                            "file",
                            Some(&meta),
                            &tags,
                            false,
                            None,
                            Some(&current_hash),
                            None,
                        ) {
                            if item.burn_after_paste {
                                arm(&state, [item.id], current);
                            }
                            if state.stack.load(Ordering::SeqCst)
                                && item.clip_type != "text"
                                && !item.is_vault
                            {
                                let label = if item.clip_type == "image" {
                                    "Screenshot".to_owned()
                                } else {
                                    Path::new(&item.content)
                                        .file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy()
                                        .to_string()
                                };
                                let _ = app.emit_to("main", "stack-item", (item.id, label));
                            }
                            let _ = app.emit("clip-added", item.id);
                        }
                    }
                }
                continue;
            }

            // 2. Check copied text
            if let Ok(text) = clipboard.get_text() {
                if !text.trim().is_empty() {
                    let current_hash = crypto::hash_content(&text);
                    if last_hash.as_deref() == Some(current_hash.as_str()) {
                        continue;
                    }
                    last_hash = Some(current_hash.clone());

                    if let Ok(mut skip) = state.skip_next_hash.lock() {
                        if skip.take().as_deref() == Some(current_hash.as_str()) {
                            previous_text = None;
                            continue;
                        }
                    }

                    let fg_app = win_fg::descriptor(true);
                    if let Ok(blacklist) = state.db.get_blacklist() {
                        if is_blacklisted(&fg_app, &blacklist)
                            || is_blacklisted(&get_active_app_descriptor(), &blacklist)
                        {
                            continue;
                        }
                    }

                    if let Some(tick) = win_fg::last_input() {
                        let source = source_name(&fg_app).to_owned();
                        let now = std::time::Instant::now();
                        if let Some((hash, owner, input, when)) = &previous_text {
                            if hash != &current_hash
                                && !source.is_empty()
                                && !owner.is_empty()
                                && owner != &source
                                && *input == tick
                                && when.elapsed() < Duration::from_millis(1200)
                            {
                                let _ = app.emit("clipboard-replaced", ());
                                if let Some(win) = app.get_webview_window("main") {
                                    let _ = win.request_user_attention(Some(
                                        tauri::UserAttentionType::Informational,
                                    ));
                                }
                            }
                        }
                        previous_text = Some((current_hash.clone(), source, tick, now));
                    }
                    let privacy_hint = win_fg::has_clipboard_privacy_hint();
                    let cleaned = classifier::clean_link(&text);
                    let url_cleaned = cleaned != text;
                    let text = cleaned;
                    let classified = classifier::classify_with_hint(&text, privacy_hint);
                    let pass = state
                        .vault_passphrase
                        .lock()
                        .ok()
                        .and_then(|guard| guard.clone());

                    let chain = state.stack.load(Ordering::SeqCst);
                    let route_to_vault = classified.is_secret && !chain;
                    let auto_ttl = if route_to_vault && state.db.auto_destruct().unwrap_or(true) {
                        Some(60)
                    } else {
                        None
                    };
                    let queue_hash = if chain {
                        Some(format!(
                            "queue:{}:{}",
                            rand::random::<u64>(),
                            crypto::hash_content(&text)
                        ))
                    } else if classified.category == "code" {
                        Some(format!("code:{}", crypto::hash_content(&text)))
                    } else {
                        None
                    };
                    let meta = serde_json::json!({
                        "source_app": source_name(&fg_app),
                        "color": classified.color_value,
                        "url_cleaned":url_cleaned,
                    })
                    .to_string();

                    if let Ok(item) = state.db.insert_or_bump_rich_clip(
                        &text,
                        if chain && classified.is_secret {
                            "text"
                        } else {
                            &classified.category
                        },
                        "text",
                        Some(&meta),
                        &classified.tags,
                        route_to_vault,
                        pass.as_deref(),
                        queue_hash.as_deref(),
                        auto_ttl,
                    ) {
                        if url_cleaned {
                            let _ = app.emit("url-cleaned", ());
                        }
                        if chain && !item.is_vault {
                            let label = if item.expires_at.is_some() {
                                "Timed clip".to_string()
                            } else {
                                item.content.chars().take(60).collect()
                            };
                            let _ = app.emit_to("main", "stack-item", (item.id, label));
                        }
                        if item.burn_after_paste {
                            arm(&state, [item.id], current);
                        }
                        if state.stack.load(Ordering::SeqCst)
                            && item.clip_type != "text"
                            && !item.is_vault
                        {
                            let label = if item.clip_type == "image" {
                                "Screenshot".to_owned()
                            } else {
                                Path::new(&item.content)
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string()
                            };
                            let _ = app.emit_to("main", "stack-item", (item.id, label));
                        }
                        let _ = app.emit("clip-added", item.id);
                    }
                    continue;
                }
            }

            // 3. Check copied images (PNG/Bitmap)
            if let Ok(img) = clipboard.get_image() {
                previous_text = None;
                let current_hash = crypto::hash_bytes(&img.bytes);
                if last_hash.as_deref() == Some(current_hash.as_str()) {
                    continue;
                }
                last_hash = Some(current_hash.clone());

                if let Ok(mut skip) = state.skip_next_hash.lock() {
                    if skip.take().as_deref() == Some(current_hash.as_str()) {
                        continue;
                    }
                }

                let fg_app = win_fg::descriptor(true);
                if let Ok(blacklist) = state.db.get_blacklist() {
                    if is_blacklisted(&fg_app, &blacklist)
                        || is_blacklisted(&get_active_app_descriptor(), &blacklist)
                    {
                        continue;
                    }
                }

                if let Ok((data_url, saved_path)) = save_image_and_thumbnail(
                    &images_dir,
                    img.width,
                    img.height,
                    &img.bytes,
                    &current_hash,
                ) {
                    let meta = serde_json::json!({
                        "source_app": source_name(&fg_app),
                        "width": img.width,
                        "height": img.height,
                        "file_path": saved_path,
                    })
                    .to_string();
                    let tags = vec!["image".to_string(), format!("{}x{}", img.width, img.height)];

                    if let Ok(item) = state.db.insert_or_bump_rich_clip(
                        &data_url,
                        "image",
                        "image",
                        Some(&meta),
                        &tags,
                        false,
                        None,
                        Some(&current_hash),
                        None,
                    ) {
                        if item.burn_after_paste {
                            arm(&state, [item.id], current);
                        }
                        if state.stack.load(Ordering::SeqCst)
                            && item.clip_type != "text"
                            && !item.is_vault
                        {
                            let label = if item.clip_type == "image" {
                                "Screenshot".to_owned()
                            } else {
                                Path::new(&item.content)
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_string()
                            };
                            let _ = app.emit_to("main", "stack-item", (item.id, label));
                        }
                        let _ = app.emit("clip-added", item.id);
                    }
                }
            }
        }
    });
}

pub fn start_self_destruct_worker(app: AppHandle) {
    thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_secs(1));

            let state = app.state::<AppState>();
            let Ok(expired_hashes) = state.db.pop_expired_clips() else {
                continue;
            };

            if expired_hashes.is_empty() {
                continue;
            }

            // Wipe active OS clipboard if it currently holds an expired clip
            if let Ok(mut clipboard) = Clipboard::new() {
                if let Ok(current_text) = clipboard.get_text() {
                    let current_hash = crypto::hash_content(&current_text);
                    if expired_hashes.iter().any(|h| h == &current_hash) {
                        let _ = clipboard.clear();
                    }
                }
            }

            let _ = app.emit("clips-updated", ());
        }
    });
}

pub fn arm(state: &AppState, ids: impl IntoIterator<Item = i64>, seq: u32) {
    let ids: Vec<_> = ids
        .into_iter()
        .filter(|id| state.db.burns(*id, None).unwrap_or(false))
        .collect();
    if let Ok(mut pending) = state.pending.lock() {
        if seq != clipboard_sequence() {
            return;
        }
        *pending = (!ids.is_empty()).then_some((seq, ids));
    }
}
pub fn finish_burn(app: AppHandle, seq: u32, ids: Vec<i64>) {
    thread::spawn(move || {
        let state = app.state::<AppState>();
        let mut removed = false;
        for id in ids {
            if state.db.consume_burn_after_paste(id).unwrap_or(false) {
                removed = true;
                let _ = app.emit("clip-burned", id);
            }
        }
        if removed {
            let _ = app.emit("clips-updated", ());
            thread::sleep(Duration::from_millis(350));
            #[cfg(windows)]
            win_fg::clear_if_current(seq);
        }
    });
}

#[cfg(any(windows, test))]
fn is_paste(ctrl: bool, shift: bool, alt: bool, v: bool, insert: bool) -> bool {
    !alt && ((ctrl && !shift && v) || (shift && !ctrl && insert))
}

#[test]
fn detect_normal_paste_but_ignore_queue_shortcuts() {
    assert!(is_paste(true, false, false, true, false));
    assert!(is_paste(false, true, false, false, true));
    assert!(!is_paste(true, true, false, true, false));
    assert!(!is_paste(true, false, true, true, false));
    assert!(!is_paste(false, false, false, true, false));
}

#[cfg(any(windows, test))]
fn file_drop_bytes(path: &str) -> Vec<u8> {
    let mut data = Vec::new();
    for value in [20u32, 0, 0, 0, 1] {
        data.extend_from_slice(&value.to_le_bytes());
    }
    for value in path.encode_utf16().chain([0, 0]) {
        data.extend_from_slice(&value.to_le_bytes());
    }
    data
}
pub fn copy_file(path: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        win_fg::copy_file(path)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("File copy requires Windows".into())
    }
}
#[test]
fn file_drop_has_unicode_header_and_terminators() {
    let data = file_drop_bytes("C:\\test.pdf");
    assert_eq!(&data[..4], &20u32.to_le_bytes());
    assert_eq!(&data[16..20], &1u32.to_le_bytes());
    assert_eq!(&data[data.len() - 4..], &[0, 0, 0, 0]);
    assert_eq!(
        String::from_utf16(
            &data[20..data.len() - 4]
                .chunks_exact(2)
                .map(|p| u16::from_le_bytes([p[0], p[1]]))
                .collect::<Vec<_>>()
        )
        .unwrap(),
        "C:\\test.pdf"
    );
}
