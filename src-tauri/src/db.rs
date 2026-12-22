use crate::crypto;
use chrono::{Duration, Utc};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipItem {
    pub id: i64,
    pub content: String,
    pub category: String,
    pub clip_type: String,
    pub metadata: Option<String>,
    pub tags: Vec<String>,
    pub is_pinned: bool,
    pub is_vault: bool,
    pub is_encrypted: bool,
    pub burn_after_paste: bool,
    pub ttl_seconds: Option<i64>,
    pub expires_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FolderCounts {
    pub all: i64,
    pub email: i64,
    pub url: i64,
    pub code: i64,
    pub secret: i64,
    pub pinned: i64,
    pub vault: i64,
}

#[derive(Deserialize, Default)]
pub struct SearchFilters {
    pub kind: String,
    pub day: String,
    pub source: String,
}

#[derive(Serialize, Deserialize)]
pub struct ArchiveEntry {
    item: ClipItem,
    hash: String,
    image: Option<String>,
}

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn init(db_path: &Path) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create database directory: {e}"))?;
        }

        let conn = Connection::open(db_path)
            .map_err(|e| format!("Failed to open SQLite database: {e}"))?;

        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA secure_delete = ON;
            CREATE TABLE IF NOT EXISTS clips (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                content TEXT NOT NULL,
                category TEXT NOT NULL,
                clip_type TEXT NOT NULL DEFAULT 'text',
                metadata TEXT,
                tags TEXT NOT NULL DEFAULT '[]',
                is_pinned INTEGER NOT NULL DEFAULT 0,
                is_vault INTEGER NOT NULL DEFAULT 0,
                is_encrypted INTEGER NOT NULL DEFAULT 0,
                burn_after_paste INTEGER NOT NULL DEFAULT 0,
                ttl_seconds INTEGER,
                expires_at TEXT,
                content_hash TEXT NOT NULL UNIQUE,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_clips_updated_at ON clips(updated_at DESC);
            CREATE INDEX IF NOT EXISTS idx_clips_category ON clips(category);
            CREATE TABLE IF NOT EXISTS vault_meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS blacklist_apps (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                app_name TEXT NOT NULL UNIQUE,
                created_at TEXT NOT NULL
            );
            ",
        )
        .map_err(|e| format!("Failed to initialize database schema: {e}"))?;

        // Safe column migrations for existing databases
        let _ = conn.execute(
            "ALTER TABLE clips ADD COLUMN burn_after_paste INTEGER NOT NULL DEFAULT 0",
            [],
        );
        let _ = conn.execute("ALTER TABLE clips ADD COLUMN expires_at TEXT", []);
        let _ = conn.execute(
            "ALTER TABLE clips ADD COLUMN clip_type TEXT NOT NULL DEFAULT 'text'",
            [],
        );
        let _ = conn.execute("ALTER TABLE clips ADD COLUMN metadata TEXT", []);
        let _ = conn.execute("ALTER TABLE clips ADD COLUMN ttl_seconds INTEGER", []);

        // Seed default excluded apps once
        let seeded: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM vault_meta WHERE key = 'blacklist_seeded'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if seeded == 0 {
            let now = Utc::now().to_rfc3339();
            for default_app in [
                "KeePass",
                "Bitwarden",
                "1Password",
                "Incognito",
                "InPrivate",
            ] {
                let _ = conn.execute(
                    "INSERT OR IGNORE INTO blacklist_apps (app_name, created_at) VALUES (?1, ?2)",
                    params![default_app, now],
                );
            }
            let _ = conn.execute(
                "INSERT OR REPLACE INTO vault_meta (key, value) VALUES ('blacklist_seeded', '1')",
                [],
            );
        }

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn insert_or_bump_clip(
        &self,
        content: &str,
        category: &str,
        tags: &[String],
        is_vault: bool,
        passphrase: Option<&str>,
    ) -> Result<ClipItem, String> {
        let auto_ttl = if is_vault && self.auto_destruct()? {
            Some(60)
        } else {
            None
        };
        self.insert_or_bump_rich_clip(
            content, category, "text", None, tags, is_vault, passphrase, None, auto_ttl,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn insert_or_bump_rich_clip(
        &self,
        content: &str,
        category: &str,
        clip_type: &str,
        metadata: Option<&str>,
        tags: &[String],
        is_vault: bool,
        passphrase: Option<&str>,
        content_hash_override: Option<&str>,
        auto_ttl_seconds: Option<i64>,
    ) -> Result<ClipItem, String> {
        let content_hash = content_hash_override
            .map(|h| h.to_string())
            .unwrap_or_else(|| crypto::hash_content(content));
        let now_dt = Utc::now();
        let now = now_dt.to_rfc3339();
        let expires_at = auto_ttl_seconds.map(|s| (now_dt + Duration::seconds(s)).to_rfc3339());
        let tags_json = serde_json::to_string(tags).unwrap_or_else(|_| "[]".to_string());

        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        let existing_id: Option<i64> = conn
            .query_row(
                "SELECT id FROM clips WHERE content_hash = ?1",
                params![content_hash],
                |row| row.get(0),
            )
            .ok();

        if let Some(id) = existing_id {
            if is_vault {
                let pass = passphrase.ok_or("Unlock the vault before saving a private clip")?;
                let encrypted = crypto::encrypt(content, pass)?;
                conn.execute(
                    "UPDATE clips SET is_vault=1, is_encrypted=1, content=?1, ttl_seconds=?3, expires_at=?4 WHERE id=?2",
                    params![encrypted, id,auto_ttl_seconds,expires_at],
                )
                .map_err(|e| e.to_string())?;
            }
            conn.execute(
                "UPDATE clips SET updated_at = ?1, category = ?2, tags = ?3, metadata = COALESCE(?4, metadata) WHERE id = ?5",
                params![now, category, tags_json, metadata, id],
            )
            .map_err(|e| format!("Failed to update existing clip: {e}"))?;
        } else {
            let (stored_content, is_encrypted) = if is_vault {
                if let Some(pass) = passphrase {
                    (crypto::encrypt(content, pass)?, true)
                } else {
                    return Err("Unlock the vault before saving a private clip".to_string());
                }
            } else {
                (content.to_string(), false)
            };

            let stored_content = if clip_type == "image" && !is_vault {
                crate::screenshots::protect_preview(&stored_content)?
            } else {
                stored_content
            };
            conn.execute(
                "INSERT INTO clips (content, category, clip_type, metadata, tags, is_pinned, is_vault, is_encrypted, burn_after_paste, ttl_seconds, expires_at, content_hash, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7, 0, ?8, ?9, ?10, ?11, ?12)",
                params![
                    stored_content,
                    category,
                    clip_type,
                    metadata,
                    tags_json,
                    if is_vault { 1 } else { 0 },
                    if is_encrypted { 1 } else { 0 },
                    auto_ttl_seconds,
                    expires_at,
                    content_hash,
                    now,
                    now
                ],
            )
            .map_err(|e| format!("Failed to insert clip: {e}"))?;
        }

        let id = conn.last_insert_rowid();
        let target_id = existing_id.unwrap_or(id);

        let mut item = Self::fetch_by_id(&conn, target_id)?;
        if item.is_vault && passphrase.is_none() {
            item.content = "••••••••••••".to_string();
        } else if item.is_encrypted {
            item.content = content.to_string();
        }
        Ok(item)
    }

    fn fetch_by_id(conn: &Connection, id: i64) -> Result<ClipItem, String> {
        conn.query_row(
            "SELECT id, content, category, clip_type, metadata, tags, is_pinned, is_vault, is_encrypted, burn_after_paste, ttl_seconds, expires_at, created_at, updated_at
             FROM clips WHERE id = ?1",
            params![id],
            Self::map_row,
        )
        .map_err(|e| format!("Failed to fetch clip {id}: {e}"))
    }

    fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ClipItem> {
        let tags_str: String = row.get(5)?;
        let tags: Vec<String> = serde_json::from_str(&tags_str).unwrap_or_default();
        Ok(ClipItem {
            id: row.get(0)?,
            content: row.get(1)?,
            category: row.get(2)?,
            clip_type: row.get(3)?,
            metadata: row.get(4)?,
            tags,
            is_pinned: row.get::<_, i64>(6)? != 0,
            is_vault: row.get::<_, i64>(7)? != 0,
            is_encrypted: row.get::<_, i64>(8)? != 0,
            burn_after_paste: row.get::<_, i64>(9)? != 0,
            ttl_seconds: row.get(10)?,
            expires_at: row.get(11)?,
            created_at: row.get(12)?,
            updated_at: row.get(13)?,
        })
    }

    pub fn get_clips(
        &self,
        folder: Option<&str>,
        search: Option<&str>,
        unlocked_passphrase: Option<&str>,
        filters: Option<&SearchFilters>,
    ) -> Result<Vec<ClipItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let folder = folder.unwrap_or("all");
        if folder == "vault" && unlocked_passphrase.is_none() {
            return Ok(Vec::new());
        }

        let mut sql = String::from(
            "SELECT id, content, category, clip_type, metadata, tags, is_pinned, is_vault, is_encrypted, burn_after_paste, ttl_seconds, expires_at, created_at, updated_at FROM clips WHERE 1=1 ",
        );
        let mut param_values: Vec<String> = Vec::new();

        match folder {
            "vault" => sql.push_str("AND is_vault = 1 "),
            "pinned" => sql.push_str("AND is_pinned = 1 AND is_vault = 0 "),
            "email" | "url" | "code" | "secret" => {
                sql.push_str("AND category = ?1 AND is_vault = 0 ");
                param_values.push(folder.to_string());
            }
            _ => sql.push_str("AND is_vault = 0 "),
        }

        if let Some(q) = search {
            let trimmed = q.trim();
            if !trimmed.is_empty() {
                let idx = param_values.len() + 1;
                sql.push_str(&format!(
                    "AND (content LIKE ?{idx} OR tags LIKE ?{idx} OR category LIKE ?{idx} OR COALESCE(metadata, '') LIKE ?{idx}) "
                ));
                param_values.push(format!("%{trimmed}%"));
            }
        }

        if let Some(filters) = filters {
            for (condition, value) in [
                ("AND category = ? ", &filters.kind),
                ("AND date(updated_at, 'localtime') = ? ", &filters.day),
                (
                    "AND instr(lower(COALESCE(json_extract(metadata, '$.source_app'), '')), lower(?)) > 0 ",
                    &filters.source,
                ),
            ] {
                if !value.is_empty() {
                    sql.push_str(condition);
                    param_values.push(value.clone());
                }
            }
        }
        sql.push_str("ORDER BY is_pinned DESC, updated_at DESC LIMIT 500");

        let mut stmt = conn
            .prepare(&sql)
            .map_err(|e| format!("Failed to prepare query: {e}"))?;

        let rows = stmt
            .query_map(
                rusqlite::params_from_iter(param_values.iter()),
                Self::map_row,
            )
            .map_err(|e| format!("Failed to query clips: {e}"))?;

        let mut items = Vec::new();
        for row in rows {
            let mut item = row.map_err(|e| format!("Row read error: {e}"))?;
            if item.is_vault {
                if let Some(pass) = unlocked_passphrase {
                    if item.is_encrypted {
                        if let Ok(plain) = crypto::decrypt(&item.content, pass) {
                            item.content = plain;
                        }
                    }
                } else {
                    item.content = "••••••••••••".to_string();
                }
            }
            if item.clip_type == "image" && (!item.is_vault || unlocked_passphrase.is_some()) {
                item.content = crate::screenshots::preview(&item.content).unwrap_or_default();
            }
            items.push(item);
        }

        Ok(items)
    }

    pub fn screenshots(&self) -> Result<Vec<ClipItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut statement=conn.prepare("SELECT id FROM clips WHERE clip_type='image' AND is_vault=0 AND (expires_at IS NULL OR expires_at>?1) ORDER BY updated_at DESC").map_err(|e|e.to_string())?;
        let ids = statement
            .query_map([Utc::now().to_rfc3339()], |r| r.get::<_, i64>(0))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let mut result = Vec::new();
        for id in ids {
            let mut item = Self::fetch_by_id(&conn, id)?;
            item.content = crate::screenshots::preview(&item.content)?;
            result.push(item);
        }
        Ok(result)
    }

    pub fn preview_path(&self, id: i64) -> Result<String, String> {
        self.conn.lock().map_err(|e|e.to_string())?.query_row("SELECT json_extract(metadata,'$.file_path') FROM clips WHERE id=?1 AND clip_type='file' AND is_vault=0 AND (expires_at IS NULL OR expires_at>?2)",params![id,Utc::now().to_rfc3339()],|r|r.get(0)).map_err(|_|"File is no longer available".into())
    }

    pub fn screenshot_path(&self, id: i64, unlocked: bool) -> Result<String, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row("SELECT json_extract(metadata,'$.file_path') FROM clips WHERE id=?1 AND clip_type='image' AND (is_vault=0 OR ?2) AND (expires_at IS NULL OR expires_at>?3)",
            params![id, unlocked, Utc::now().to_rfc3339()], |r|r.get(0)).map_err(|_|"Screenshot locked or no longer available".into())
    }

    pub fn queue_kind(&self, id: i64) -> Result<String, String> {
        self.conn.lock().map_err(|e|e.to_string())?.query_row("SELECT clip_type FROM clips WHERE id=?1 AND is_vault=0 AND (expires_at IS NULL OR expires_at>?2)",params![id,Utc::now().to_rfc3339()],|r|r.get(0)).map_err(|_|"Queued clip is no longer available".into())
    }

    pub fn queue_text(&self, id: i64) -> Result<String, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row("SELECT content FROM clips WHERE id=?1 AND is_vault=0 AND clip_type IN ('text','file') AND (expires_at IS NULL OR expires_at>?2)",
            params![id,Utc::now().to_rfc3339()], |r|r.get(0)).map_err(|_|"Queued clip is no longer available".into())
    }

    pub fn archive(&self, pass: Option<&str>, images: &Path) -> Result<Vec<ArchiveEntry>, String> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn.prepare("SELECT id, content, category, clip_type, metadata, tags, is_pinned, is_vault, is_encrypted, burn_after_paste, ttl_seconds, expires_at, created_at, updated_at, content_hash FROM clips ORDER BY id").map_err(|e|e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok((Self::map_row(row)?, row.get::<_, String>(14)?))
            })
            .map_err(|e| e.to_string())?;
        let mut result = Vec::new();
        for row in rows {
            let (mut item, hash) = row.map_err(|e| e.to_string())?;
            if item.is_vault {
                let pin = pass.ok_or("Unlock the vault to include private clips")?;
                if item.is_encrypted {
                    item.content = crypto::decrypt(&item.content, pin)?;
                }
            }
            let image = if item.clip_type == "image" {
                let meta: serde_json::Value =
                    serde_json::from_str(item.metadata.as_deref().unwrap_or("{}"))
                        .map_err(|e| e.to_string())?;
                let path = Path::new(meta["file_path"].as_str().ok_or("Missing image path")?);
                if path.parent() != Some(images) {
                    return Err("Unexpected image location".into());
                }
                item.content = crate::screenshots::preview(&item.content)?;
                Some(STANDARD.encode(crate::screenshots::load(images, path)?))
            } else {
                None
            };
            result.push(ArchiveEntry { item, hash, image });
        }
        Ok(result)
    }

    pub fn restore(
        &self,
        entries: Vec<ArchiveEntry>,
        pass: Option<&str>,
        images: &Path,
    ) -> Result<usize, String> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        let mut count = 0;
        for entry in entries {
            let mut item = entry.item;
            if let Some(expiry) = &item.expires_at {
                if chrono::DateTime::parse_from_rfc3339(expiry).map_err(|e| e.to_string())?
                    <= Utc::now()
                {
                    continue;
                }
            }
            if tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM clips WHERE content_hash=?1)",
                    [&entry.hash],
                    |r| r.get::<_, bool>(0),
                )
                .map_err(|e| e.to_string())?
            {
                continue;
            }
            if item.clip_type == "image" {
                item.content = crate::screenshots::protect_preview(&item.content)?;
            }
            let content = if item.is_vault {
                crypto::encrypt(
                    &item.content,
                    pass.ok_or("Unlock or set up the vault before restoring private clips")?,
                )?
            } else {
                item.content
            };
            if item.clip_type == "image" {
                let bytes = STANDARD
                    .decode(entry.image.ok_or("Missing image in backup")?)
                    .map_err(|e| e.to_string())?;
                let digest = crypto::hash_bytes(&bytes)
                    .replace('/', "_")
                    .replace('+', "-");

                let mut meta: serde_json::Value =
                    serde_json::from_str(item.metadata.as_deref().unwrap_or("{}"))
                        .map_err(|e| e.to_string())?;
                if !meta.is_object() {
                    return Err("Invalid image metadata".into());
                }
                std::fs::create_dir_all(images).map_err(|e| e.to_string())?;
                let path = crate::screenshots::save(images, &format!("restored-{digest}"), &bytes)?;
                meta["file_path"] = serde_json::json!(path);
                item.metadata = Some(meta.to_string());
            }
            tx.execute("INSERT INTO clips (content,category,clip_type,metadata,tags,is_pinned,is_vault,is_encrypted,burn_after_paste,ttl_seconds,expires_at,content_hash,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
                params![content,item.category,item.clip_type,item.metadata,serde_json::json!(item.tags).to_string(),item.is_pinned,item.is_vault,item.is_vault,item.burn_after_paste,item.ttl_seconds,item.expires_at,entry.hash,item.created_at,item.updated_at]).map_err(|e|e.to_string())?;
            count += 1;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(count)
    }

    pub fn get_counts(&self) -> Result<FolderCounts, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut counts = FolderCounts::default();

        counts.all = conn
            .query_row("SELECT COUNT(*) FROM clips WHERE is_vault = 0", [], |r| {
                r.get(0)
            })
            .unwrap_or(0);
        counts.email = conn
            .query_row(
                "SELECT COUNT(*) FROM clips WHERE is_vault = 0 AND category = 'email'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        counts.url = conn
            .query_row(
                "SELECT COUNT(*) FROM clips WHERE is_vault = 0 AND category = 'url'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        counts.code = conn
            .query_row(
                "SELECT COUNT(*) FROM clips WHERE is_vault = 0 AND category = 'code'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        counts.secret = conn
            .query_row(
                "SELECT COUNT(*) FROM clips WHERE is_vault = 0 AND category = 'secret'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        counts.pinned = conn
            .query_row(
                "SELECT COUNT(*) FROM clips WHERE is_vault = 0 AND is_pinned = 1",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        counts.vault = conn
            .query_row("SELECT COUNT(*) FROM clips WHERE is_vault = 1", [], |r| {
                r.get(0)
            })
            .unwrap_or(0);

        Ok(counts)
    }

    pub fn toggle_pin(&self, id: i64) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE clips SET is_pinned = CASE WHEN is_pinned = 1 THEN 0 ELSE 1 END WHERE id = ?1",
            params![id],
        )
        .map_err(|e| format!("Failed to toggle pin: {e}"))?;

        let pinned: i64 = conn
            .query_row(
                "SELECT is_pinned FROM clips WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .map_err(|e| format!("Failed to read pin state: {e}"))?;

        Ok(pinned != 0)
    }

    pub fn set_self_destruct(
        &self,
        id: i64,
        burn_after_paste: bool,
        ttl_seconds: Option<i64>,
    ) -> Result<ClipItem, String> {
        let expires_at =
            ttl_seconds.map(|secs| (Utc::now() + Duration::seconds(secs)).to_rfc3339());
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE clips SET burn_after_paste = ?1, ttl_seconds = ?2, expires_at = ?3 WHERE id = ?4",
            params![
                if burn_after_paste { 1 } else { 0 },
                ttl_seconds,
                expires_at,
                id
            ],
        )
        .map_err(|e| format!("Failed to update self-destruct settings: {e}"))?;

        Self::fetch_by_id(&conn, id)
    }

    pub fn burns(&self, id: i64, hash: Option<&str>) -> Result<bool, String> {
        self.conn.lock().map_err(|e|e.to_string())?.query_row(
            "SELECT EXISTS(SELECT 1 FROM clips WHERE id=?1 AND burn_after_paste=1 AND (?2 IS NULL OR content_hash=?2))",
            params![id,hash],|row|row.get(0)).map_err(|e|e.to_string())
    }

    pub fn consume_burn_after_paste(&self, id: i64) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let deleted = conn
            .execute(
                "DELETE FROM clips WHERE id = ?1 AND burn_after_paste = 1",
                params![id],
            )
            .map_err(|e| format!("Failed to burn clip: {e}"))?;
        Ok(deleted > 0)
    }

    /// Finds and deletes all expired clips, returning their content hashes so the OS clipboard can be wiped if needed.
    pub fn pop_expired_clips(&self) -> Result<Vec<String>, String> {
        let now = Utc::now().to_rfc3339();
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        let mut stmt = conn
            .prepare("SELECT id, content_hash FROM clips WHERE expires_at IS NOT NULL AND expires_at <= ?1")
            .map_err(|e| e.to_string())?;

        let expired: Vec<(i64, String)> = stmt
            .query_map(params![now], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        let mut hashes = Vec::with_capacity(expired.len());
        for (id, hash) in expired {
            conn.execute("DELETE FROM clips WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?;
            hashes.push(hash);
        }

        Ok(hashes)
    }

    pub fn move_to_vault(&self, id: i64, passphrase: Option<&str>) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let item = Self::fetch_by_id(&conn, id)?;
        if item.is_vault {
            return Ok(());
        }

        let (stored_content, is_encrypted) = if let Some(pass) = passphrase {
            (crypto::encrypt(&item.content, pass)?, 1)
        } else {
            return Err("Unlock the vault before moving a clip".into());
        };

        conn.execute(
            "UPDATE clips SET is_vault = 1, is_encrypted = ?1, content = ?2 WHERE id = ?3",
            params![is_encrypted, stored_content, id],
        )
        .map_err(|e| format!("Failed to move clip to vault: {e}"))?;

        Ok(())
    }

    pub fn encrypt_pending_vault_items(&self, passphrase: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT id, content FROM clips WHERE is_vault = 1 AND is_encrypted = 0")
            .map_err(|e| e.to_string())?;
        let rows: Vec<(i64, String)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();

        for (id, plain) in rows {
            let encrypted = crypto::encrypt(&plain, passphrase)?;
            conn.execute(
                "UPDATE clips SET content = ?1, is_encrypted = 1 WHERE id = ?2",
                params![encrypted, id],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Deletes a clip by id and returns its content_hash so the OS clipboard can be wiped if it still holds it.
    pub fn delete_clip(&self, id: i64) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let hash: Option<String> = conn
            .query_row(
                "SELECT content_hash FROM clips WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .ok();
        conn.execute("DELETE FROM clips WHERE id = ?1", params![id])
            .map_err(|e| format!("Failed to delete clip: {e}"))?;
        Ok(hash)
    }

    pub fn clear_non_pinned(&self) -> Result<usize, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let affected = conn
            .execute("DELETE FROM clips WHERE is_pinned = 0 AND is_vault = 0", [])
            .map_err(|e| format!("Failed to clear clips: {e}"))?;
        Ok(affected)
    }

    pub fn has_vault_passphrase(&self) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM vault_meta WHERE key = 'passphrase_hash'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        Ok(exists > 0)
    }

    pub fn set_vault_passphrase(&self, passphrase: &str) -> Result<(), String> {
        let hash = crypto::hash_passphrase(passphrase)?;
        {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            conn.execute(
                "INSERT INTO vault_meta (key, value) VALUES ('passphrase_hash', ?1)",
                params![hash],
            )
            .map_err(|e| format!("Failed to store vault PIN hash: {e}"))?;
        }
        self.encrypt_pending_vault_items(passphrase)?;
        Ok(())
    }

    pub fn verify_vault_passphrase(&self, passphrase: &str) -> Result<bool, String> {
        let stored_hash: Option<String> = {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            conn.query_row(
                "SELECT value FROM vault_meta WHERE key = 'passphrase_hash'",
                [],
                |r| r.get(0),
            )
            .ok()
        };

        let valid = match stored_hash {
            Some(expected) => crypto::verify_passphrase(passphrase, &expected),
            None => false,
        };

        if valid {
            self.encrypt_pending_vault_items(passphrase)?;
        }

        Ok(valid)
    }

    pub fn auto_destruct(&self) -> Result<bool, String> {
        self.conn.lock().map_err(|e|e.to_string())?.query_row("SELECT COALESCE((SELECT value FROM vault_meta WHERE key='vault_auto_destruct'),'1')",[],|r|r.get::<_,String>(0)).map(|v|v=="1").map_err(|e|e.to_string())
    }
    pub fn set_auto_destruct(&self, enabled: bool) -> Result<(), String> {
        self.conn
            .lock()
            .map_err(|e| e.to_string())?
            .execute(
                "INSERT OR REPLACE INTO vault_meta(key,value) VALUES('vault_auto_destruct',?1)",
                [if enabled { "1" } else { "0" }],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn get_blacklist(&self) -> Result<Vec<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT app_name FROM blacklist_apps ORDER BY app_name COLLATE NOCASE ASC")
            .map_err(|e| e.to_string())?;
        let apps: Vec<String> = stmt
            .query_map([], |r| r.get(0))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();
        Ok(apps)
    }

    pub fn add_blacklist_app(&self, app_name: &str) -> Result<Vec<String>, String> {
        let trimmed = app_name.trim();
        if trimmed.is_empty() {
            return Err("App name cannot be empty".to_string());
        }
        {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT OR IGNORE INTO blacklist_apps (app_name, created_at) VALUES (?1, ?2)",
                params![trimmed, now],
            )
            .map_err(|e| format!("Failed to add excluded app: {e}"))?;
        }
        self.get_blacklist()
    }

    pub fn remove_blacklist_app(&self, app_name: &str) -> Result<Vec<String>, String> {
        {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            conn.execute(
                "DELETE FROM blacklist_apps WHERE app_name = ?1",
                params![app_name],
            )
            .map_err(|e| format!("Failed to remove excluded app: {e}"))?;
        }
        self.get_blacklist()
    }
}

#[cfg(test)]
mod history_tests {
    use super::*;

    fn database() -> Database {
        Database::init(Path::new(":memory:")).unwrap()
    }

    #[test]
    fn burn_matches_current_clip_and_respects_cancellation() {
        let db = database();
        let clip = db
            .insert_or_bump_clip("one", "text", &[], false, None)
            .unwrap();
        db.set_self_destruct(clip.id, true, None).unwrap();
        assert!(
            db.burns(clip.id, Some(&crypto::hash_content("one")))
                .unwrap()
        );
        assert!(
            !db.burns(clip.id, Some(&crypto::hash_content("two")))
                .unwrap()
        );
        db.set_self_destruct(clip.id, false, None).unwrap();
        assert!(!db.consume_burn_after_paste(clip.id).unwrap());
        db.set_self_destruct(clip.id, true, None).unwrap();
        assert!(db.consume_burn_after_paste(clip.id).unwrap());
        assert!(db.queue_text(clip.id).is_err());
        assert!(!db.consume_burn_after_paste(clip.id).unwrap());
    }

    #[test]
    fn duplicates_keep_pin_and_filters_use_latest_source() {
        let db = database();
        let add = |source: &str| {
            db.insert_or_bump_rich_clip(
                "hello",
                "text",
                "text",
                Some(&serde_json::json!({"source_app":source}).to_string()),
                &[],
                false,
                None,
                None,
                None,
            )
            .unwrap()
        };
        let initial = add("Editor");
        db.toggle_pin(initial.id).unwrap();
        let latest = add("Browser");
        assert_eq!(latest.id, initial.id);
        assert!(latest.is_pinned && latest.updated_at >= initial.updated_at);
        assert_eq!(db.get_counts().unwrap().all, 1);
        let mut filters = SearchFilters {
            kind: "text".into(),
            source: "brow".into(),
            day: chrono::Local::now().format("%F").to_string(),
        };
        assert_eq!(
            db.get_clips(Some("pinned"), Some("ell"), None, Some(&filters))
                .unwrap()
                .len(),
            1
        );
        filters.source = "Editor".into();
        assert!(
            db.get_clips(None, None, None, Some(&filters))
                .unwrap()
                .is_empty()
        );
        assert_eq!(db.clear_non_pinned().unwrap(), 0);
    }

    #[test]
    fn queue_rejects_private_expired_and_deleted_clips() {
        let db = database();
        let clip = db
            .insert_or_bump_clip("hello", "text", &[], false, None)
            .unwrap();
        assert_eq!(db.queue_text(clip.id).unwrap(), "hello");
        db.set_self_destruct(clip.id, false, Some(-1)).unwrap();
        assert!(db.queue_text(clip.id).is_err());
        assert_eq!(
            db.pop_expired_clips().unwrap(),
            vec![crypto::hash_content("hello")]
        );
        assert!(db.queue_text(clip.id).is_err());
        let vault = db
            .insert_or_bump_clip("example", "secret", &[], true, Some("pin"))
            .unwrap();
        assert!(db.queue_text(vault.id).is_err());
        db.set_self_destruct(vault.id, true, None).unwrap();
        assert!(db.consume_burn_after_paste(vault.id).unwrap());
    }

    #[test]
    fn backup_merge_is_atomic_and_private_entries_use_destination_pin() {
        let src = database();
        let dest = database();
        let path = Path::new("unused");
        src.insert_or_bump_clip("one", "text", &[], false, None)
            .unwrap();
        assert!(
            src.insert_or_bump_clip("private", "secret", &[], true, None)
                .is_err()
        );
        src.insert_or_bump_clip("private", "secret", &[], true, Some("original"))
            .unwrap();
        assert!(src.archive(None, path).is_err());
        let export = || src.archive(Some("original"), path).unwrap();
        assert!(dest.restore(export(), None, path).is_err());
        assert_eq!(dest.get_counts().unwrap().all, 0);
        assert_eq!(
            dest.restore(export(), Some("destination"), path).unwrap(),
            2
        );
        assert_eq!(
            dest.restore(export(), Some("destination"), path).unwrap(),
            0
        );
        let items = dest
            .get_clips(Some("vault"), None, Some("destination"), None)
            .unwrap();
        assert_eq!(items[0].content, "private");
        assert!(items[0].is_encrypted);
    }
}
