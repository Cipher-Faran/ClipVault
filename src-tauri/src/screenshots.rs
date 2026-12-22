use base64::{Engine, engine::general_purpose::STANDARD};
use std::path::Path;

const PREFIX: &str = "dpapi:v1:";

#[cfg(windows)]
fn transform(bytes: &[u8], protect: bool) -> Result<Vec<u8>, String> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len().try_into().map_err(|_| "Screenshot too large")?,
        pbData: bytes.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // DPAPI reads the input during this call and allocates the result with LocalAlloc.
    unsafe {
        let ok = if protect {
            CryptProtectData(
                &input,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        };
        if ok == 0 || output.pbData.is_null() {
            return Err(format!(
                "Windows screenshot protection failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        let result = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        LocalFree(output.pbData.cast());
        Ok(result)
    }
}

#[cfg(not(windows))]
fn transform(_: &[u8], _: bool) -> Result<Vec<u8>, String> {
    Err("Windows account protection unavailable".into())
}

pub fn protect_preview(value: &str) -> Result<String, String> {
    if !cfg!(windows) {
        return Ok(value.to_owned());
    }
    Ok(format!(
        "{PREFIX}{}",
        STANDARD.encode(transform(value.as_bytes(), true)?)
    ))
}

pub fn preview(value: &str) -> Result<String, String> {
    let Some(encoded) = value.strip_prefix(PREFIX) else {
        return Ok(value.to_owned());
    };
    let encrypted = STANDARD.decode(encoded).map_err(|e| e.to_string())?;
    String::from_utf8(transform(&encrypted, false)?).map_err(|e| e.to_string())
}

pub fn save(folder: &Path, name: &str, bytes: &[u8]) -> Result<std::path::PathBuf, String> {
    use std::io::Write;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("Expected PNG data".into());
    }
    let (extension, data) = if cfg!(windows) {
        ("cvimg", transform(bytes, true)?)
    } else {
        ("png", bytes.to_vec())
    };
    let path = folder.join(format!("{name}.{extension}"));
    if path.exists() {
        if load(folder, &path)? == bytes {
            return Ok(path);
        }
        return Err("Image name conflict".into());
    }
    let mut file = std::fs::File::create_new(&path).map_err(|e| e.to_string())?;
    if let Err(error) = file.write_all(&data).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = std::fs::remove_file(&path);
        return Err(error.to_string());
    }
    Ok(path)
}

pub fn load(folder: &Path, path: &Path) -> Result<Vec<u8>, String> {
    let dir = folder.canonicalize().map_err(|e| e.to_string())?;
    let file = path.canonicalize().map_err(|e| e.to_string())?;
    if file.parent() != Some(dir.as_path()) {
        return Err("Choose a ZyphClip screenshot".into());
    }
    let data = std::fs::read(&file).map_err(|e| e.to_string())?;
    let bytes = match file.extension().and_then(|ext| ext.to_str()) {
        Some("cvimg") => transform(&data, false)?,
        Some("png") => data,
        _ => return Err("Unsupported screenshot format".into()),
    };
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("Invalid screenshot".into());
    }
    Ok(bytes)
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn user_protection_and_legacy_import() {
        let dir = std::env::temp_dir().join(format!("zyphclip-check-{}", rand::random::<u64>()));
        std::fs::create_dir(&dir).unwrap();
        let png = include_bytes!("../icons/32x32.png");
        let path = save(&dir, "test", png).unwrap();
        assert_ne!(std::fs::read(&path).unwrap(), png);
        assert_eq!(load(&dir, &path).unwrap(), png);
        assert!(load(dir.parent().unwrap(), &path).is_err());
        let plain = dir.join("legacy.png");
        std::fs::write(&plain, png).unwrap();
        assert_eq!(load(&dir, &plain).unwrap(), png);
        let encoded = protect_preview("preview").unwrap();
        assert_ne!(encoded, "preview");
        assert_eq!(preview(&encoded).unwrap(), "preview");
        std::fs::remove_file(plain).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
