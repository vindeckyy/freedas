//! SQLite persistence for sessions, messages, parts, usage, and memory.
mod router_ops;
mod session_ops;

use rusqlite::{Connection, Error as SqlError, OptionalExtension, params};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use freedas_core::Result;

pub struct Db {
    conn: Mutex<Connection>,
    data_dir: Option<std::path::PathBuf>,
    prompt_history_ready: AtomicBool,
    memories_fts_ready: AtomicBool,
}

/// (scope, kind, text, confidence, project_id) columns of one memory row.
pub type MemoryRow = (String, String, String, String, Option<String>);

/// Rolling 5-hour quota window duration in milliseconds.
pub const WINDOW_5H_MS: i64 = 5 * 3_600 * 1_000;
/// Rolling 7-day quota window duration in milliseconds.
pub const WINDOW_7D_MS: i64 = 7 * 86_400 * 1_000;

impl std::fmt::Debug for Db {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Db").finish_non_exhaustive()
    }
}

/// Full v4 base schema for brand-new databases (excluding `prompt_history` and
/// `memories_fts`, which are initialized lazily on first access).
const BASE_SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS projects (id TEXT PRIMARY KEY, root TEXT NOT NULL, canonical TEXT NOT NULL UNIQUE, created_at INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS sessions (id TEXT PRIMARY KEY, project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE, parent_id TEXT REFERENCES sessions(id) ON DELETE SET NULL, title TEXT NOT NULL, agent TEXT NOT NULL, model_provider TEXT, model_id TEXT, model_variant TEXT, workspace_id TEXT, status TEXT NOT NULL, archived INTEGER NOT NULL DEFAULT 0, cwd TEXT, interactive INTEGER NOT NULL DEFAULT 1, metadata TEXT NOT NULL DEFAULT '{}', created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS sessions_project_updated ON sessions(project_id, updated_at DESC);
CREATE INDEX IF NOT EXISTS sessions_updated ON sessions(updated_at DESC);
CREATE INDEX IF NOT EXISTS sessions_created ON sessions(created_at DESC, id DESC);
CREATE INDEX IF NOT EXISTS sessions_cwd_updated ON sessions(cwd, updated_at DESC);
CREATE TABLE IF NOT EXISTS messages (id TEXT PRIMARY KEY, session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE, role TEXT NOT NULL, model TEXT, usage TEXT, error TEXT, metadata TEXT NOT NULL DEFAULT '{}', created_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS messages_session_created ON messages(session_id, created_at);
CREATE TABLE IF NOT EXISTS parts (id TEXT PRIMARY KEY, session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE, message_id TEXT NOT NULL REFERENCES messages(id) ON DELETE CASCADE, idx INTEGER NOT NULL, kind TEXT NOT NULL, data TEXT NOT NULL, created_at INTEGER NOT NULL, UNIQUE(message_id, idx));
CREATE INDEX IF NOT EXISTS parts_session_kind ON parts(session_id, kind);
CREATE INDEX IF NOT EXISTS idx_parts_session_msg ON parts(session_id, message_id, idx);
CREATE TABLE IF NOT EXISTS permissions (id TEXT PRIMARY KEY, session_id TEXT REFERENCES sessions(id) ON DELETE CASCADE, action TEXT NOT NULL, resource TEXT NOT NULL, effect TEXT NOT NULL, scope TEXT NOT NULL, created_at INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS todos (session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE, id TEXT NOT NULL, content TEXT NOT NULL, status TEXT NOT NULL, priority TEXT NOT NULL, PRIMARY KEY(session_id, id));
CREATE TABLE IF NOT EXISTS snapshots (id TEXT PRIMARY KEY, session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE, message_id TEXT NOT NULL, commit_sha TEXT NOT NULL, created_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS snapshots_session_message ON snapshots(session_id, message_id);
CREATE TABLE IF NOT EXISTS usage (id TEXT PRIMARY KEY, session_id TEXT REFERENCES sessions(id) ON DELETE SET NULL, workspace_id TEXT, provider TEXT NOT NULL, model TEXT NOT NULL, input_tokens INTEGER NOT NULL DEFAULT 0, output_tokens INTEGER NOT NULL DEFAULT 0, cache_read_tokens INTEGER NOT NULL DEFAULT 0, cache_write_tokens INTEGER NOT NULL DEFAULT 0, cost_usd REAL NOT NULL DEFAULT 0, kind TEXT NOT NULL, created_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS usage_session ON usage(session_id);
CREATE INDEX IF NOT EXISTS usage_created_at ON usage(created_at);
CREATE INDEX IF NOT EXISTS usage_provider_created ON usage(provider, created_at);
CREATE TABLE IF NOT EXISTS tool_usage (id TEXT PRIMARY KEY, session_id TEXT REFERENCES sessions(id) ON DELETE SET NULL, tool TEXT NOT NULL, calls INTEGER NOT NULL DEFAULT 1, duration_ms INTEGER NOT NULL DEFAULT 0, created_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS tool_usage_session_created ON tool_usage(session_id, created_at);
CREATE TABLE IF NOT EXISTS memories (id TEXT PRIMARY KEY, scope TEXT NOT NULL, project_id TEXT REFERENCES projects(id) ON DELETE CASCADE, kind TEXT NOT NULL, text TEXT NOT NULL, source_session TEXT, confidence REAL NOT NULL DEFAULT 0.8, embedding BLOB, created_at INTEGER NOT NULL, last_used_at INTEGER);
CREATE TABLE IF NOT EXISTS router_stats (task_class TEXT NOT NULL, model TEXT NOT NULL, attempts INTEGER NOT NULL DEFAULT 0, successes INTEGER NOT NULL DEFAULT 0, failures INTEGER NOT NULL DEFAULT 0, total_cost_usd REAL NOT NULL DEFAULT 0, updated_at INTEGER NOT NULL, PRIMARY KEY(task_class, model));
CREATE TABLE IF NOT EXISTS redo_stack (id INTEGER PRIMARY KEY AUTOINCREMENT, session_id TEXT NOT NULL, message_id TEXT NOT NULL, commit_sha TEXT NOT NULL, messages_json TEXT NOT NULL DEFAULT '{}', created_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS redo_stack_session ON redo_stack(session_id);
CREATE TABLE IF NOT EXISTS memory_tombstones (text_hash TEXT PRIMARY KEY, created_at INTEGER NOT NULL);
";

const SCHEMA_V1: &str = "
CREATE TABLE IF NOT EXISTS projects (id TEXT PRIMARY KEY, root TEXT NOT NULL, canonical TEXT NOT NULL UNIQUE, created_at INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS sessions (id TEXT PRIMARY KEY, project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE, parent_id TEXT REFERENCES sessions(id) ON DELETE SET NULL, title TEXT NOT NULL, agent TEXT NOT NULL, model_provider TEXT, model_id TEXT, model_variant TEXT, workspace_id TEXT, status TEXT NOT NULL, archived INTEGER NOT NULL DEFAULT 0, metadata TEXT NOT NULL DEFAULT '{}', created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS sessions_project_updated ON sessions(project_id, updated_at DESC);
CREATE TABLE IF NOT EXISTS messages (id TEXT PRIMARY KEY, session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE, role TEXT NOT NULL, model TEXT, usage TEXT, error TEXT, metadata TEXT NOT NULL DEFAULT '{}', created_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS messages_session_created ON messages(session_id, created_at);
CREATE TABLE IF NOT EXISTS parts (id TEXT PRIMARY KEY, session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE, message_id TEXT NOT NULL REFERENCES messages(id) ON DELETE CASCADE, idx INTEGER NOT NULL, kind TEXT NOT NULL, data TEXT NOT NULL, created_at INTEGER NOT NULL, UNIQUE(message_id, idx));
CREATE INDEX IF NOT EXISTS parts_session_kind ON parts(session_id, kind);
CREATE INDEX IF NOT EXISTS idx_parts_session_msg ON parts(session_id, message_id, idx);
CREATE TABLE IF NOT EXISTS permissions (id TEXT PRIMARY KEY, session_id TEXT REFERENCES sessions(id) ON DELETE CASCADE, action TEXT NOT NULL, resource TEXT NOT NULL, effect TEXT NOT NULL, scope TEXT NOT NULL, created_at INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS todos (session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE, id TEXT NOT NULL, content TEXT NOT NULL, status TEXT NOT NULL, priority TEXT NOT NULL, PRIMARY KEY(session_id, id));
CREATE TABLE IF NOT EXISTS snapshots (id TEXT PRIMARY KEY, session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE, message_id TEXT NOT NULL, commit_sha TEXT NOT NULL, created_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS snapshots_session_message ON snapshots(session_id, message_id);
CREATE TABLE IF NOT EXISTS usage (id TEXT PRIMARY KEY, session_id TEXT REFERENCES sessions(id) ON DELETE SET NULL, workspace_id TEXT, provider TEXT NOT NULL, model TEXT NOT NULL, input_tokens INTEGER NOT NULL DEFAULT 0, output_tokens INTEGER NOT NULL DEFAULT 0, cache_read_tokens INTEGER NOT NULL DEFAULT 0, cache_write_tokens INTEGER NOT NULL DEFAULT 0, cost_usd REAL NOT NULL DEFAULT 0, kind TEXT NOT NULL, created_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS usage_session ON usage(session_id);
CREATE INDEX IF NOT EXISTS usage_created_at ON usage(created_at);
CREATE INDEX IF NOT EXISTS usage_provider_created ON usage(provider, created_at);
CREATE TABLE IF NOT EXISTS tool_usage (id TEXT PRIMARY KEY, session_id TEXT REFERENCES sessions(id) ON DELETE SET NULL, tool TEXT NOT NULL, calls INTEGER NOT NULL DEFAULT 1, duration_ms INTEGER NOT NULL DEFAULT 0, created_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS tool_usage_session_created ON tool_usage(session_id, created_at);
CREATE TABLE IF NOT EXISTS memories (id TEXT PRIMARY KEY, scope TEXT NOT NULL, project_id TEXT REFERENCES projects(id) ON DELETE CASCADE, kind TEXT NOT NULL, text TEXT NOT NULL, source_session TEXT, confidence REAL NOT NULL DEFAULT 0.8, embedding BLOB, created_at INTEGER NOT NULL, last_used_at INTEGER);
CREATE TABLE IF NOT EXISTS router_stats (task_class TEXT NOT NULL, model TEXT NOT NULL, attempts INTEGER NOT NULL DEFAULT 0, successes INTEGER NOT NULL DEFAULT 0, failures INTEGER NOT NULL DEFAULT 0, total_cost_usd REAL NOT NULL DEFAULT 0, updated_at INTEGER NOT NULL, PRIMARY KEY(task_class, model));
CREATE TABLE IF NOT EXISTS redo_stack (id INTEGER PRIMARY KEY AUTOINCREMENT, session_id TEXT NOT NULL, message_id TEXT NOT NULL, commit_sha TEXT NOT NULL, messages_json TEXT NOT NULL DEFAULT '{}', created_at INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS redo_stack_session ON redo_stack(session_id);
CREATE TABLE IF NOT EXISTS memory_tombstones (text_hash TEXT PRIMARY KEY, created_at INTEGER NOT NULL);
";

/// Backfills the four indexes added to `SCHEMA_V1` late; databases already
/// at version 1 lack them, and `IF NOT EXISTS` makes this a no-op for fresh
/// databases that applied `SCHEMA_V1` after the indexes were added.
const SCHEMA_V2: &str = "
CREATE INDEX IF NOT EXISTS parts_session_kind ON parts(session_id, kind);
CREATE INDEX IF NOT EXISTS snapshots_session_message ON snapshots(session_id, message_id);
CREATE INDEX IF NOT EXISTS tool_usage_session_created ON tool_usage(session_id, created_at);
CREATE INDEX IF NOT EXISTS redo_stack_session ON redo_stack(session_id);
 ";

/// Forgotten memories: their text hashes are tombstoned so a later distill
/// or import cannot silently re-learn a fact the operator deleted.
const SCHEMA_V3: &str = "
CREATE TABLE IF NOT EXISTS memory_tombstones (text_hash TEXT PRIMARY KEY, created_at INTEGER NOT NULL);
";

/// Lazy cross-session prompt history DDL, created on first prompt-history use.
const PROMPT_HISTORY_SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS prompt_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id TEXT,
    cwd TEXT NOT NULL DEFAULT '',
    prompt_text TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS prompt_history_created ON prompt_history(created_at DESC, id DESC);
CREATE INDEX IF NOT EXISTS prompt_history_project_created ON prompt_history(project_id, created_at DESC, id DESC);
CREATE INDEX IF NOT EXISTS prompt_history_cwd_created ON prompt_history(cwd, created_at DESC, id DESC);
";

/// Lazy FTS5 index and sync triggers for `memories`, created on first memory
/// write or FTS query so cold DB open pays no FTS5 initialization cost.
const MEMORIES_FTS_SCHEMA: &str = "
CREATE VIRTUAL TABLE IF NOT EXISTS memories_fts USING fts5(text, content='memories', content_rowid='rowid');
CREATE TRIGGER IF NOT EXISTS memories_ai AFTER INSERT ON memories BEGIN INSERT INTO memories_fts(rowid, text) VALUES (new.rowid, new.text); END;
CREATE TRIGGER IF NOT EXISTS memories_ad AFTER DELETE ON memories BEGIN INSERT INTO memories_fts(memories_fts, rowid, text) VALUES('delete', old.rowid, old.text); END;
CREATE TRIGGER IF NOT EXISTS memories_au AFTER UPDATE ON memories BEGIN INSERT INTO memories_fts(memories_fts, rowid, text) VALUES('delete', old.rowid, old.text); INSERT INTO memories_fts(rowid, text) VALUES (new.rowid, new.text); END;
";

/// Legacy v3 -> v4 session index backfill; columns `cwd` and `interactive`
/// are checked and added via `ALTER TABLE` during migration.
const SCHEMA_V4_SESSIONS: &str = "
CREATE INDEX IF NOT EXISTS sessions_updated ON sessions(updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_parts_session_msg ON parts(session_id, message_id, idx);
CREATE INDEX IF NOT EXISTS usage_created_at ON usage(created_at);
CREATE INDEX IF NOT EXISTS usage_provider_created ON usage(provider, created_at);
";

fn ensure_memories_fts_conn(conn: &Connection) -> Result<()> {
    let had_fts = conn
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'memories_fts'",
            [],
            |_| Ok(true),
        )
        .optional()?
        .unwrap_or(false);
    let triggers: i64 = if had_fts {
        conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'trigger' AND name IN ('memories_ai', 'memories_ad', 'memories_au')",
            [],
            |r| r.get(0),
        )?
    } else {
        0
    };
    if !had_fts || triggers < 3 {
        conn.execute_batch(MEMORIES_FTS_SCHEMA)?;
        let has_rows = conn
            .query_row("SELECT 1 FROM memories LIMIT 1", [], |_| Ok(true))
            .optional()?
            .unwrap_or(false);
        if has_rows {
            conn.execute(
                "INSERT INTO memories_fts(memories_fts) VALUES('rebuild')",
                [],
            )?;
        }
    }
    Ok(())
}

fn ensure_parts_session_msg_index(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE INDEX IF NOT EXISTS idx_parts_session_msg ON parts(session_id, message_id, idx);
         CREATE INDEX IF NOT EXISTS sessions_created ON sessions(created_at DESC, id DESC);
         CREATE INDEX IF NOT EXISTS usage_created_at ON usage(created_at);
         CREATE INDEX IF NOT EXISTS usage_provider_created ON usage(provider, created_at);",
    )?;
    Ok(())
}

fn table_has_column(conn: &Connection, table: &str, column: &str) -> Result<bool> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let cols = stmt
        .query_map([], |r| r.get::<_, String>(1))?
        .collect::<std::result::Result<Vec<_>, SqlError>>()?;
    Ok(cols.iter().any(|c| c == column))
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version > 4 {
        return Err(freedas_core::FreedasError::Other(format!(
            "database schema version {version} is newer than this build (4)"
        )));
    }
    if version == 4 {
        ensure_parts_session_msg_index(conn)?;
        return Ok(());
    }
    if version == 0 {
        let has_tables = conn
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' LIMIT 1",
                [],
                |_| Ok(true),
            )
            .optional()?
            .unwrap_or(false);
        if !has_tables {
            conn.execute_batch(BASE_SCHEMA)?;
            conn.pragma_update(None, "user_version", 4)?;
            return Ok(());
        }
    }
    if version < 1 {
        conn.execute_batch(SCHEMA_V1)?;
        conn.pragma_update(None, "user_version", 1)?;
        ensure_memories_fts_conn(conn)?;
    }
    if version < 2 {
        conn.execute_batch(SCHEMA_V2)?;
        conn.pragma_update(None, "user_version", 2)?;
    }
    if version < 3 {
        conn.execute_batch(SCHEMA_V3)?;
        conn.pragma_update(None, "user_version", 3)?;
    }
    if version < 4 {
        conn.execute_batch(SCHEMA_V4_SESSIONS)?;
        if !table_has_column(conn, "sessions", "cwd")? {
            conn.execute("ALTER TABLE sessions ADD COLUMN cwd TEXT", [])?;
        }
        if !table_has_column(conn, "sessions", "interactive")? {
            conn.execute(
                "ALTER TABLE sessions ADD COLUMN interactive INTEGER NOT NULL DEFAULT 1",
                [],
            )?;
        }
        conn.execute(
            "CREATE INDEX IF NOT EXISTS sessions_cwd_updated ON sessions(cwd, updated_at DESC)",
            [],
        )?;
        conn.pragma_update(None, "user_version", 4)?;
    }
    Ok(())
}

/// Remap `keep_from_message_id` inside compaction message metadata when message
/// IDs change during fork/import. Fast-path avoids JSON parsing for normal rows.
pub(crate) fn remap_compaction_metadata<'a>(
    metadata: &'a str,
    msg_map: &std::collections::HashMap<String, String>,
) -> std::borrow::Cow<'a, str> {
    if !metadata.contains("keep_from_message_id") {
        return std::borrow::Cow::Borrowed(metadata);
    }
    let Ok(mut v) = serde_json::from_str::<serde_json::Value>(metadata) else {
        return std::borrow::Cow::Borrowed(metadata);
    };
    if let Some(old_id) = v
        .get("keep_from_message_id")
        .and_then(|x| x.as_str())
        .map(str::to_string)
        && let Some(new_id) = msg_map.get(&old_id)
        && let Some(obj) = v.as_object_mut()
    {
        obj.insert(
            "keep_from_message_id".into(),
            serde_json::Value::String(new_id.clone()),
        );
        return std::borrow::Cow::Owned(v.to_string());
    }
    std::borrow::Cow::Borrowed(metadata)
}

/// Clamp a caller-supplied row limit to the range SQLite can bind.
fn limit_i64(limit: usize) -> i64 {
    i64::try_from(limit).unwrap_or(i64::MAX)
}
/// Snapshot SHAs (`^[0-9a-f]{4,64}$`): short or full lowercase hex object names.
fn is_valid_commit_sha(s: &str) -> bool {
    (4..=64).contains(&s.len()) && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Live write paths get the same SHA check as the import path: an empty
/// string stays allowed (it is the "no snapshot" sentinel), but anything
/// else must look like a git object name before it is stored and later fed
/// back to git commands.
fn check_commit_sha(s: &str) -> Result<()> {
    if !s.is_empty() && !is_valid_commit_sha(s) {
        return Err(freedas_core::FreedasError::Other(format!(
            "invalid commit sha `{s}`: expected 4-64 lowercase hex"
        )));
    }
    Ok(())
}

/// Clamp `days` to a non-negative millisecond window that cannot overflow.
fn days_ago(days: Option<i64>) -> i64 {
    let now = freedas_core::paths::now_ms();
    match days {
        Some(d) if d > 0 => now.saturating_sub(d.saturating_mul(86_400_000)).max(0),
        _ => 0,
    }
}

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let existed = path.exists();
        let mut conn = Connection::open(path)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if existed
                && let Ok(md) = std::fs::metadata(path)
                && md.permissions().mode() & 0o077 != 0
            {
                static WARNED: std::sync::Once = std::sync::Once::new();
                WARNED.call_once(|| {
                    eprintln!(
                        "warning: database file {} had permissive mode; tightened to 0600",
                        path.display()
                    );
                });
            }
        }
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "busy_timeout", 5000)?;
        conn.pragma_update(None, "cache_size", -512)?;
        conn.set_prepared_statement_cache_capacity(64);
        migrate(&mut conn)?;
        let _ = conn.execute_batch("PRAGMA shrink_memory;");
        #[cfg(unix)]
        {
            // Tighten the db file and WAL sidecars after WAL mode creates
            // them: transcripts are credentials-adjacent and must not sit
            // world-readable on multi-user hosts.
            use std::os::unix::fs::PermissionsExt;
            for suffix in ["", "-wal", "-shm"] {
                let p = if suffix.is_empty() {
                    path.to_path_buf()
                } else {
                    let mut os = path.as_os_str().to_os_string();
                    os.push(suffix);
                    std::path::PathBuf::from(os)
                };
                if p.exists() {
                    let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
                }
            }
        }
        let data_dir = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf);
        Ok(Self {
            conn: Mutex::new(conn),
            data_dir,
            prompt_history_ready: AtomicBool::new(false),
            memories_fts_ready: AtomicBool::new(false),
        })
    }

    pub fn memory() -> Result<Self> {
        let mut conn = Connection::open_in_memory()?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "cache_size", -512)?;
        conn.set_prepared_statement_cache_capacity(64);
        migrate(&mut conn)?;
        let _ = conn.execute_batch("PRAGMA shrink_memory;");
        Ok(Self {
            conn: Mutex::new(conn),
            data_dir: None,
            prompt_history_ready: AtomicBool::new(false),
            memories_fts_ready: AtomicBool::new(false),
        })
    }

    /// Release spare SQLite page-cache memory back to the allocator.
    pub fn shrink_memory(&self) {
        let _ = self.lock().execute_batch("PRAGMA shrink_memory;");
    }

    /// Count `memories_fts*` tables/shadow tables and sync triggers in `sqlite_master`.
    pub fn memories_fts_object_count(&self) -> Result<i64> {
        Ok(self.lock().query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name LIKE 'memories_fts%' OR name IN ('memories_ai', 'memories_ad', 'memories_au')",
            [],
            |r| r.get(0),
        )?)
    }

    pub(crate) fn lock(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().expect("db mutex")
    }

    /// Lazily create `prompt_history` and its indexes once per `Db` handle.
    pub(crate) fn ensure_prompt_history_schema(&self, conn: &Connection) -> Result<()> {
        if !self.prompt_history_ready.load(Ordering::Acquire) {
            conn.execute_batch(PROMPT_HISTORY_SCHEMA)?;
            self.prompt_history_ready.store(true, Ordering::Release);
        }
        Ok(())
    }

    /// Lazily create `memories_fts` and its sync triggers once per `Db` handle,
    /// rebuilding if rows pre-existed without an index or triggers.
    pub(crate) fn ensure_memories_fts_schema(&self, conn: &Connection) -> Result<()> {
        if !self.memories_fts_ready.load(Ordering::Acquire) {
            ensure_memories_fts_conn(conn)?;
            self.memories_fts_ready.store(true, Ordering::Release);
        }
        Ok(())
    }

    pub fn ensure_project(&self, root: &Path) -> Result<String> {
        let root_str = root.to_string_lossy().to_string();
        let canonical = root
            .canonicalize()
            .unwrap_or_else(|_| root.to_path_buf())
            .to_string_lossy()
            .to_string();
        let now = freedas_core::paths::now_ms();
        let conn = self.lock();
        // Fast read-only hit for an already-registered project: avoids a
        // SQLite WAL write transaction on every CLI/TUI startup.
        if let Some(id) = conn
            .prepare_cached("SELECT id FROM projects WHERE canonical = ?1")?
            .query_row(params![canonical], |r| r.get::<_, String>(0))
            .optional()?
        {
            return Ok(id);
        }
        // `canonical` is UNIQUE, so a losing cross-process insert is a no-op and
        // the re-select returns the winner's id.
        conn.prepare_cached(
            "INSERT OR IGNORE INTO projects (id, root, canonical, created_at) VALUES (?1, ?2, ?3, ?4)",
        )?
        .execute(params![format!("prj_{}", ulid::Ulid::generate()), root_str, canonical, now])?;
        Ok(conn
            .prepare_cached("SELECT id FROM projects WHERE canonical = ?1")?
            .query_row(params![canonical], |r| r.get(0))?)
    }

    pub fn create_session(
        &self,
        project_id: &str,
        agent: &str,
        title: &str,
        workspace: Option<&str>,
    ) -> Result<String> {
        let id = format!("ses_{}", ulid::Ulid::generate());
        let now = freedas_core::paths::now_ms();
        self.lock()
            .prepare_cached(
                "INSERT INTO sessions (id, project_id, title, agent, workspace_id, status, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, 'idle', ?6, ?6)",
            )?
            .execute(params![id, project_id, title, agent, workspace, now])?;
        Ok(id)
    }

    /// Record the parent of a subagent session (no-op when the id is unknown).
    pub fn set_session_parent(&self, id: &str, parent_id: &str) -> Result<()> {
        self.lock()
            .prepare_cached("UPDATE sessions SET parent_id = ?1 WHERE id = ?2")?
            .execute(params![parent_id, id])?;
        Ok(())
    }

    /// Project root and agent for a stored session (`None` when unknown).
    pub fn session_context(&self, id: &str) -> Result<Option<(String, String)>> {
        let conn = self.lock();
        Ok(conn
            .prepare_cached(
                "SELECT p.root, s.agent FROM sessions s JOIN projects p ON p.id = s.project_id WHERE s.id = ?1",
            )?
            .query_row(params![id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?)
    }

    /// Most recently updated non-archived top-level session. Subagent children
    /// carry `parent_id` and must not win `--continue` over their parent.
    pub fn latest_root_session(&self, project_id: &str) -> Result<Option<SessionRow>> {
        let conn = self.lock();
        conn.prepare_cached(
            "SELECT id, title, agent, status, parent_id, created_at, updated_at, archived FROM sessions WHERE project_id = ?1 AND parent_id IS NULL AND archived = 0 ORDER BY updated_at DESC LIMIT 1",
        )?
        .query_row(params![project_id], Self::row_to_session)
        .optional()
        .map_err(Into::into)
    }

    fn row_to_session(r: &rusqlite::Row<'_>) -> std::result::Result<SessionRow, SqlError> {
        Ok(SessionRow {
            id: r.get(0)?,
            title: r.get(1)?,
            agent: r.get(2)?,
            status: r.get(3)?,
            parent_id: r.get(4)?,
            created_at: r.get(5)?,
            updated_at: r.get(6)?,
            archived: r.get::<_, i64>(7)? != 0,
        })
    }

    pub fn list_sessions(&self, project_id: &str, limit: usize) -> Result<Vec<SessionRow>> {
        self.list_sessions_filtered(project_id, limit, false, false)
    }

    pub fn list_sessions_filtered(
        &self,
        project_id: &str,
        limit: usize,
        include_archived: bool,
        only_archived: bool,
    ) -> Result<Vec<SessionRow>> {
        let conn = self.lock();
        let sql = if only_archived {
            "SELECT id, title, agent, status, parent_id, created_at, updated_at, archived FROM sessions WHERE project_id = ?1 AND archived = 1 ORDER BY updated_at DESC LIMIT ?2"
        } else if include_archived {
            "SELECT id, title, agent, status, parent_id, created_at, updated_at, archived FROM sessions WHERE project_id = ?1 ORDER BY updated_at DESC LIMIT ?2"
        } else {
            "SELECT id, title, agent, status, parent_id, created_at, updated_at, archived FROM sessions WHERE project_id = ?1 AND archived = 0 ORDER BY updated_at DESC LIMIT ?2"
        };
        let mut stmt = conn.prepare_cached(sql)?;
        let rows = stmt
            .query_map(params![project_id, limit_i64(limit)], Self::row_to_session)?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    /// List sessions across every project (with each session's project root),
    /// for `freedas resume --all` and cross-project inspection.
    pub fn list_all_sessions(
        &self,
        limit: usize,
        include_archived: bool,
    ) -> Result<Vec<(SessionRow, String)>> {
        let conn = self.lock();
        let sql = if include_archived {
            "SELECT s.id, s.title, s.agent, s.status, s.parent_id, s.created_at, s.updated_at, s.archived, p.root FROM sessions s JOIN projects p ON p.id = s.project_id ORDER BY s.updated_at DESC LIMIT ?1"
        } else {
            "SELECT s.id, s.title, s.agent, s.status, s.parent_id, s.created_at, s.updated_at, s.archived, p.root FROM sessions s JOIN projects p ON p.id = s.project_id WHERE s.archived = 0 ORDER BY s.updated_at DESC LIMIT ?1"
        };
        let mut stmt = conn.prepare_cached(sql)?;
        let rows = stmt
            .query_map(params![limit_i64(limit)], |r| {
                Ok((Self::row_to_session(r)?, r.get::<_, String>(8)?))
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    /// Archive or unarchive a session. Returns `true` when the row existed.
    pub fn set_session_archived(&self, session_id: &str, archived: bool) -> Result<bool> {
        let updated = self.lock().execute(
            "UPDATE sessions SET archived = ?1, updated_at = ?2 WHERE id = ?3",
            params![
                i64::from(archived),
                freedas_core::paths::now_ms(),
                session_id
            ],
        )?;
        Ok(updated > 0)
    }

    /// Archive a session. Returns `true` when the row existed.
    pub fn archive_session(&self, session_id: &str) -> Result<bool> {
        self.set_session_archived(session_id, true)
    }

    /// Unarchive a session. Returns `true` when the row existed.
    pub fn unarchive_session(&self, session_id: &str) -> Result<bool> {
        self.set_session_archived(session_id, false)
    }

    /// Database health summary for `freedas doctor`: `(integrity_ok, sessions, memories)`.
    pub fn quick_check(&self) -> Result<(bool, i64, i64)> {
        let conn = self.lock();
        let status: String = conn.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
        let sessions: i64 = conn.query_row("SELECT COUNT(*) FROM sessions", [], |r| r.get(0))?;
        let memories: i64 = conn.query_row("SELECT COUNT(*) FROM memories", [], |r| r.get(0))?;
        Ok((status.eq_ignore_ascii_case("ok"), sessions, memories))
    }
    /// Remove a message and everything after it (used by revert), creating the
    /// redo entry in the same transaction. The redo row id is returned
    /// alongside the capture so callers thread it into `attach_redo_messages`
    /// instead of looking up the latest row.
    pub fn delete_messages_from(
        &self,
        session_id: &str,
        message_id: &str,
        commit_sha: &str,
    ) -> Result<(DeletedSet, i64)> {
        check_commit_sha(commit_sha)?;
        let mut conn = self.lock();
        ensure_redo_table(&conn)?;
        let tx = conn.transaction()?;
        let (removed, at) = capture_from(&tx, session_id, message_id)?;
        delete_captured(&tx, session_id, at, &removed)?;
        tx.execute(
            "INSERT INTO redo_stack (session_id, message_id, commit_sha, messages_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                session_id,
                message_id,
                commit_sha,
                serde_json::to_string(&removed)?,
                freedas_core::paths::now_ms()
            ],
        )?;
        let redo_id = tx.last_insert_rowid();
        tx.commit()?;
        Ok((removed, redo_id))
    }

    /// Undo in one transaction: capture the rows, delete them, and push the
    /// redo entry. Nothing is removed unless the redo entry is stored too.
    /// Returns the redo row id from the same transaction so callers thread
    /// it instead of looking up the latest redo row.
    pub fn undo_messages(
        &self,
        session_id: &str,
        message_id: &str,
        commit_sha: &str,
    ) -> Result<(DeletedSet, i64)> {
        check_commit_sha(commit_sha)?;
        let mut conn = self.lock();
        ensure_redo_table(&conn)?;
        let tx = conn.transaction()?;
        let (removed, at) = capture_from(&tx, session_id, message_id)?;
        delete_captured(&tx, session_id, at, &removed)?;
        tx.execute(
            "INSERT INTO redo_stack (session_id, message_id, commit_sha, messages_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                session_id,
                message_id,
                commit_sha,
                serde_json::to_string(&removed)?,
                freedas_core::paths::now_ms()
            ],
        )?;
        let redo_id = tx.last_insert_rowid();
        tx.commit()?;
        Ok((removed, redo_id))
    }

    /// Message-scoped writes take the owning session id so a confused caller
    /// cannot update another session's rows (message ids are unguessable but
    /// the check is cheap).
    pub fn set_message_model(
        &self,
        session_id: &str,
        message_id: &str,
        model: &serde_json::Value,
    ) -> Result<()> {
        self.lock()
            .prepare_cached("UPDATE messages SET model = ?3 WHERE id = ?2 AND session_id = ?1")?
            .execute(params![session_id, message_id, model.to_string()])?;
        Ok(())
    }

    pub fn set_message_usage(
        &self,
        session_id: &str,
        message_id: &str,
        usage: &serde_json::Value,
    ) -> Result<()> {
        self.lock()
            .prepare_cached("UPDATE messages SET usage = ?3 WHERE id = ?2 AND session_id = ?1")?
            .execute(params![session_id, message_id, usage.to_string()])?;
        Ok(())
    }

    /// Record the concrete model a session is using. Routed runs store
    /// `freedas`/`auto`; pinned runs store the provider and model ID.
    pub fn set_session_model(
        &self,
        session_id: &str,
        provider: &str,
        model_id: &str,
        variant: Option<&str>,
    ) -> Result<()> {
        self.lock()
            .prepare_cached(
                "UPDATE sessions SET model_provider = ?2, model_id = ?3, model_variant = ?4, updated_at = ?5 WHERE id = ?1",
            )?
            .execute(params![
                session_id,
                provider,
                model_id,
                variant,
                freedas_core::paths::now_ms()
            ])?;
        Ok(())
    }

    /// Distinct `provider/id` model identifiers recorded across session history
    /// (both current session pins and past assistant messages).
    pub fn distinct_session_models(&self) -> Result<Vec<String>> {
        let conn = self.lock();
        let mut seen = std::collections::BTreeSet::new();
        let mut out = Vec::new();
        {
            let mut stmt = conn.prepare(
                "SELECT DISTINCT model_provider, model_id FROM sessions WHERE model_provider IS NOT NULL AND model_id IS NOT NULL",
            )?;
            let rows =
                stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            for row in rows {
                let (prov, id) = row?;
                let prov = prov.trim();
                let id = id.trim();
                if !prov.is_empty() && !id.is_empty() {
                    let full = format!("{prov}/{id}");
                    if seen.insert(full.clone()) {
                        out.push(full);
                    }
                }
            }
        }
        {
            let mut stmt = conn.prepare("SELECT DISTINCT model FROM messages WHERE model != ''")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
            for row in rows {
                let raw = row?;
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw)
                    && let (Some(prov), Some(id)) = (
                        v.get("provider").and_then(|x| x.as_str()).map(str::trim),
                        v.get("id").and_then(|x| x.as_str()).map(str::trim),
                    )
                    && !prov.is_empty()
                    && !id.is_empty()
                {
                    let full = format!("{prov}/{id}");
                    if seen.insert(full.clone()) {
                        out.push(full);
                    }
                }
            }
        }
        Ok(out)
    }

    /// Token and cost totals for one session.
    pub fn session_usage(&self, session_id: &str) -> Result<(i64, i64, f64)> {
        let conn = self.lock();
        let row = conn
            .prepare_cached(
                "SELECT COALESCE(SUM(input_tokens),0), COALESCE(SUM(output_tokens),0), COALESCE(SUM(cost_usd),0) FROM usage WHERE session_id = ?1",
            )?
            .query_row(params![session_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        Ok(row)
    }

    /// Batched token and cost totals for recent sessions in one project.
    pub fn sessions_usage(
        &self,
        project_id: &str,
        limit: usize,
        include_archived: bool,
        only_archived: bool,
    ) -> Result<Vec<(String, i64, i64, f64)>> {
        let conn = self.lock();
        let filter = if only_archived {
            "project_id = ?1 AND archived = 1"
        } else if include_archived {
            "project_id = ?1"
        } else {
            "project_id = ?1 AND archived = 0"
        };
        let sql = format!(
            "SELECT s.id, COALESCE(SUM(u.input_tokens),0), COALESCE(SUM(u.output_tokens),0), COALESCE(SUM(u.cost_usd),0) \
             FROM (SELECT id, updated_at FROM sessions WHERE {filter} ORDER BY updated_at DESC LIMIT ?2) s \
             LEFT JOIN usage u ON u.session_id = s.id \
             GROUP BY s.id \
             ORDER BY s.updated_at DESC"
        );
        let mut stmt = conn.prepare_cached(&sql)?;
        let rows = stmt
            .query_map(params![project_id, limit_i64(limit)], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    /// Metadata of the most recent assistant message, which carries the
    /// router decision for that step.
    pub fn last_router_decision(&self, project_id: &str) -> Result<Option<String>> {
        let conn = self.lock();
        let row: Option<String> = conn
            .prepare_cached(
                "SELECT m.metadata FROM messages m JOIN sessions s ON s.id = m.session_id WHERE s.project_id = ?1 AND m.role = 'assistant' ORDER BY m.created_at DESC, m.rowid DESC LIMIT 1",
            )?
            .query_row(params![project_id], |r| r.get(0))
            .optional()?;
        Ok(row)
    }

    /// Most recent compaction summary for a session, with the time it was made.
    pub fn latest_compaction(&self, session_id: &str) -> Result<Option<(i64, String)>> {
        let conn = self.lock();
        let row: Option<(i64, String)> = conn
            .prepare_cached(
                "SELECT created_at, data FROM parts WHERE session_id = ?1 AND kind = 'compaction' ORDER BY created_at DESC, rowid DESC LIMIT 1",
            )?
            .query_row(params![session_id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?;
        Ok(row.and_then(|(ts, data)| {
            serde_json::from_str::<serde_json::Value>(&data)
                .ok()
                .and_then(|v| v["summary"].as_str().map(|s| (ts, s.to_string())))
        }))
    }

    fn is_valid_snapshot_project_id(project_id: &str) -> bool {
        !project_id.is_empty()
            && project_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    }

    /// Move a session to another project. Snapshot rows follow the session
    /// (they are keyed by `session_id`), but the shadow-git repo lives under
    /// `snapshots/<project_id>/`; copy it so undo/redo keep working after `/move`.
    pub fn move_session(&self, id: &str, project_id: &str) -> Result<bool> {
        let conn = self.lock();
        let old_project: Option<String> = conn
            .prepare_cached("SELECT project_id FROM sessions WHERE id = ?1")?
            .query_row(params![id], |r| r.get(0))
            .optional()?;
        let n = conn
            .prepare_cached("UPDATE sessions SET project_id = ?2, updated_at = ?3 WHERE id = ?1")?
            .execute(params![id, project_id, freedas_core::paths::now_ms()])?;
        drop(conn);
        if n > 0
            && let Some(old) = old_project
            && old != project_id
        {
            self.carry_snapshot_dir(&old, project_id);
        }
        Ok(n > 0)
    }

    /// Best-effort copy (fallback: symlink) of the shadow-git store to the new
    /// project id dir. Failures are ignored: the DB move already succeeded and
    /// a missing repo only disables undo/redo, it must not fail `/move`.
    fn carry_snapshot_dir(&self, old_project: &str, new_project: &str) {
        let Some(data_dir) = self.data_dir.as_deref() else {
            return;
        };
        if !Self::is_valid_snapshot_project_id(old_project)
            || !Self::is_valid_snapshot_project_id(new_project)
        {
            return;
        }
        let src = data_dir.join("snapshots").join(old_project);
        let dst = data_dir.join("snapshots").join(new_project);
        if src == dst || !src.exists() || dst.symlink_metadata().is_ok() {
            return;
        }
        if Self::copy_dir_recursive(&src, &dst).is_err() {
            #[cfg(unix)]
            let _ = std::os::unix::fs::symlink(&src, &dst);
        }
    }

    /// Recursive copy for the shadow-git store (`repo.git/`, `index`, `excludes`).
    fn copy_dir_recursive(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dst)?;
        for entry in std::fs::read_dir(src)? {
            let entry = entry?;
            let ft = entry.file_type()?;
            if ft.is_symlink() {
                continue;
            }
            let from = entry.path();
            let to = dst.join(entry.file_name());
            if ft.is_dir() {
                Self::copy_dir_recursive(&from, &to)?;
            } else {
                std::fs::copy(&from, &to)?;
            }
        }
        Ok(())
    }

    pub fn delete_session(&self, id: &str) -> Result<bool> {
        let mut conn = self.lock();
        let project_id: Option<String> = conn
            .prepare_cached("SELECT project_id FROM sessions WHERE id = ?1")?
            .query_row(params![id], |r| r.get(0))
            .optional()?;
        // usage/tool_usage keep rows with session_id NULL on delete, which
        // would keep billing and stats counts for a deleted session.
        let tx = conn.transaction()?;
        tx.prepare_cached("DELETE FROM usage WHERE session_id = ?1")?
            .execute(params![id])?;
        tx.prepare_cached("DELETE FROM tool_usage WHERE session_id = ?1")?
            .execute(params![id])?;
        tx.prepare_cached("DELETE FROM redo_stack WHERE session_id = ?1")?
            .execute(params![id])?;
        let n = tx
            .prepare_cached("DELETE FROM sessions WHERE id = ?1")?
            .execute(params![id])?;
        tx.commit()?;
        let deleted = n > 0;
        let should_prune = if deleted
            && let Some(pid) = project_id.as_deref()
            && Self::is_valid_snapshot_project_id(pid)
        {
            let remaining: i64 = conn
                .prepare_cached("SELECT COUNT(*) FROM sessions WHERE project_id = ?1")?
                .query_row(params![pid], |r| r.get(0))
                .unwrap_or(1);
            remaining == 0
        } else {
            false
        };
        // Release the connection before touching the filesystem so another
        // thread cannot block behind disk cleanup.
        drop(conn);
        if should_prune
            && let Some(pid) = project_id.as_deref()
            && let Some(data_dir) = self.data_dir.as_deref()
        {
            let _ = std::fs::remove_dir_all(data_dir.join("snapshots").join(pid));
        }
        Ok(deleted)
    }

    pub fn add_message(
        &self,
        session_id: &str,
        role: &str,
        metadata: &serde_json::Value,
    ) -> Result<String> {
        let id = format!("msg_{}", ulid::Ulid::generate());
        let now = freedas_core::paths::now_ms();
        self.lock()
            .prepare_cached("INSERT INTO messages (id, session_id, role, metadata, created_at) VALUES (?1, ?2, ?3, ?4, ?5)")?
            .execute(params![id, session_id, role, metadata.to_string(), now])?;
        Ok(id)
    }

    pub fn add_part(
        &self,
        session_id: &str,
        message_id: &str,
        idx: i64,
        kind: &str,
        data: &serde_json::Value,
    ) -> Result<String> {
        let id = format!("prt_{}", ulid::Ulid::generate());
        let now = freedas_core::paths::now_ms();
        self.lock()
            .prepare_cached("INSERT INTO parts (id, session_id, message_id, idx, kind, data, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)")?
            .execute(params![id, session_id, message_id, idx, kind, data.to_string(), now])?;
        Ok(id)
    }

    pub fn list_messages(&self, session_id: &str) -> Result<Vec<MessageRow>> {
        let conn = self.lock();
        let mut stmt = conn.prepare_cached(
            "SELECT id, role, model, usage, error, metadata, created_at FROM messages WHERE session_id = ?1 ORDER BY created_at, rowid",
        )?;
        let rows = stmt
            .query_map(params![session_id], |r| {
                Ok(MessageRow {
                    id: r.get(0)?,
                    role: r.get(1)?,
                    model: r.get(2)?,
                    usage: r.get(3)?,
                    error: r.get(4)?,
                    metadata: r.get(5)?,
                    created_at: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    fn row_to_part_at(
        r: &rusqlite::Row<'_>,
        offset: usize,
    ) -> std::result::Result<PartRow, SqlError> {
        Ok(PartRow {
            id: r.get(offset)?,
            idx: r.get(offset + 1)?,
            kind: r.get(offset + 2)?,
            data: r.get(offset + 3)?,
            created_at: r.get(offset + 4)?,
        })
    }

    pub fn list_parts(&self, session_id: &str, message_id: &str) -> Result<Vec<PartRow>> {
        let conn = self.lock();
        let mut stmt = conn.prepare_cached(
            "SELECT id, idx, kind, data, created_at FROM parts WHERE message_id = ?2 AND session_id = ?1 ORDER BY idx",
        )?;
        let rows = stmt
            .query_map(params![session_id, message_id], |r| {
                Self::row_to_part_at(r, 0)
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    /// Fetch parts for the specified `message_ids` within `session_id` under
    /// one connection lock, grouped by `message_id` and ordered by `idx`.
    /// Uses `idx_parts_session_msg (session_id, message_id, idx)` so callers
    /// that skip compacted history or tail-slice a transcript avoid reading
    /// earlier parts across the whole session.
    pub fn list_parts_for_message_ids(
        &self,
        session_id: &str,
        message_ids: &[&str],
    ) -> Result<std::collections::HashMap<String, Vec<PartRow>>> {
        let mut grouped: std::collections::HashMap<String, Vec<PartRow>> =
            std::collections::HashMap::with_capacity(message_ids.len());
        if message_ids.is_empty() {
            return Ok(grouped);
        }
        let conn = self.lock();
        let mut stmt = conn.prepare_cached(
            "SELECT id, idx, kind, data, created_at FROM parts WHERE session_id = ?1 AND message_id = ?2 ORDER BY idx",
        )?;
        for &message_id in message_ids {
            if grouped.contains_key(message_id) {
                continue;
            }
            let rows = stmt
                .query_map(params![session_id, message_id], |r| {
                    Self::row_to_part_at(r, 0)
                })?
                .collect::<std::result::Result<Vec<_>, SqlError>>()?;
            if !rows.is_empty() {
                grouped.insert(message_id.to_string(), rows);
            }
        }
        Ok(grouped)
    }

    /// Fetch all parts for `session_id` in one query, grouped by `message_id` and ordered by `idx`.
    pub fn list_parts_for_session(
        &self,
        session_id: &str,
    ) -> Result<std::collections::HashMap<String, Vec<PartRow>>> {
        let conn = self.lock();
        let mut stmt = conn.prepare_cached(
            "SELECT message_id, id, idx, kind, data, created_at \
             FROM parts WHERE session_id = ?1 ORDER BY message_id, idx",
        )?;
        let mut grouped: std::collections::HashMap<String, Vec<PartRow>> =
            std::collections::HashMap::new();
        let mut rows = stmt.query(params![session_id])?;
        while let Some(r) = rows.next()? {
            let message_id: String = r.get(0)?;
            let part = Self::row_to_part_at(r, 1)?;
            grouped.entry(message_id).or_default().push(part);
        }
        Ok(grouped)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_usage(
        &self,
        session_id: Option<&str>,
        provider: &str,
        model: &str,
        input: u64,
        output: u64,
        cache_read: u64,
        cache_write: u64,
        cost: f64,
        kind: &str,
    ) -> Result<()> {
        let id = format!("usg_{}", ulid::Ulid::generate());
        let now = freedas_core::paths::now_ms();
        self.lock()
            .prepare_cached("INSERT INTO usage (id, session_id, provider, model, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, cost_usd, kind, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)")?
            .execute(params![id, session_id, provider, model, input as i64, output as i64, cache_read as i64, cache_write as i64, cost, kind, now])?;
        Ok(())
    }

    pub fn record_tool_usage(&self, session_id: &str, tool: &str, duration_ms: i64) -> Result<()> {
        let id = format!("tls_{}", ulid::Ulid::generate());
        let now = freedas_core::paths::now_ms();
        self.lock()
            .prepare_cached("INSERT INTO tool_usage (id, session_id, tool, calls, duration_ms, created_at) VALUES (?1, ?2, ?3, 1, ?4, ?5)")?
            .execute(params![id, session_id, tool, duration_ms, now])?;
        Ok(())
    }

    pub fn usage_totals(
        &self,
        days: Option<i64>,
        project_id: Option<&str>,
        model_filter: Option<&str>,
    ) -> Result<Vec<UsageTotal>> {
        let conn = self.lock();
        let mut stmt = conn.prepare_cached(
            "SELECT provider, model, COALESCE(SUM(input_tokens),0), COALESCE(SUM(output_tokens),0), \
                    COALESCE(SUM(cache_read_tokens),0), COALESCE(SUM(cost_usd),0), COUNT(*) \
             FROM usage WHERE created_at >= ?1 \
               AND (?2 IS NULL OR session_id IN (SELECT id FROM sessions WHERE project_id = ?2)) \
               AND (?3 IS NULL OR model = ?3) \
             GROUP BY provider, model ORDER BY SUM(cost_usd) DESC",
        )?;
        let rows = stmt
            .query_map(params![days_ago(days), project_id, model_filter], |r| {
                Ok(UsageTotal {
                    provider: r.get(0)?,
                    model: r.get(1)?,
                    input: r.get(2)?,
                    output: r.get(3)?,
                    cache_read: r.get(4)?,
                    cost: r.get(5)?,
                    calls: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    /// Aggregate input tokens, output tokens, and USD cost for a single session
    /// using the `usage_session` index.
    pub fn session_usage_totals(&self, session_id: &str) -> Result<(i64, i64, f64)> {
        let conn = self.lock();
        let row = conn
            .prepare_cached(
                "SELECT COALESCE(SUM(input_tokens),0), COALESCE(SUM(output_tokens),0), COALESCE(SUM(cost_usd),0) \
                 FROM usage WHERE session_id = ?1",
            )?
            .query_row(params![session_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        Ok(row)
    }

    fn build_usage_window_sql(
        group_by_provider: bool,
        has_provider: bool,
        has_project: bool,
    ) -> String {
        use std::fmt::Write as _;

        let select_provider = if group_by_provider {
            "provider"
        } else {
            "NULL"
        };
        let mut sql = format!(
            "SELECT {select_provider}, COUNT(*), COALESCE(SUM(input_tokens), 0), \
             COALESCE(SUM(output_tokens), 0), COALESCE(SUM(cache_read_tokens), 0), \
             COALESCE(SUM(cost_usd), 0.0), MIN(created_at) \
             FROM usage WHERE created_at >= ?1 AND created_at <= ?2"
        );
        let mut next_param = 3usize;
        if has_provider {
            let _ = write!(&mut sql, " AND provider = ?{next_param}");
            next_param += 1;
        }
        if has_project {
            let _ = write!(
                &mut sql,
                " AND session_id IN (SELECT id FROM sessions WHERE project_id = ?{next_param})"
            );
        }
        if group_by_provider {
            sql.push_str(
                " GROUP BY provider \
                 ORDER BY (COALESCE(SUM(input_tokens), 0) + COALESCE(SUM(output_tokens), 0)) DESC, \
                 COUNT(*) DESC, provider ASC",
            );
        }
        sql
    }

    fn query_usage_window(
        &self,
        now_ms: i64,
        window_ms: i64,
        provider: Option<&str>,
        project_id: Option<&str>,
        group_by_provider: bool,
    ) -> Result<Vec<UsageWindowSummary>> {
        let window_ms = window_ms.max(0);
        let cutoff = now_ms.saturating_sub(window_ms).max(0);
        let sql = Self::build_usage_window_sql(
            group_by_provider,
            provider.is_some(),
            project_id.is_some(),
        );
        let mut bind: Vec<&dyn rusqlite::ToSql> = vec![&cutoff, &now_ms];
        if let Some(ref p) = provider {
            bind.push(p);
        }
        if let Some(ref pid) = project_id {
            bind.push(pid);
        }
        let conn = self.lock();
        let mut stmt = conn.prepare_cached(&sql)?;
        let rows = stmt
            .query_map(rusqlite::params_from_iter(bind), |r| {
                let row_provider: Option<String> = r.get(0)?;
                Ok(UsageWindowSummary {
                    window_ms,
                    provider: row_provider.or_else(|| provider.map(str::to_string)),
                    turns: r.get::<_, i64>(1)?.max(0) as u64,
                    input: r.get::<_, i64>(2)?.max(0) as u64,
                    output: r.get::<_, i64>(3)?.max(0) as u64,
                    cache_read: r.get::<_, i64>(4)?.max(0) as u64,
                    cost: r.get(5)?,
                    oldest_at_ms: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    /// Aggregate rolling usage inside `[now_ms - window_ms, now_ms]` for an
    /// optional provider and/or project.
    pub fn usage_window_at(
        &self,
        now_ms: i64,
        window_ms: i64,
        provider: Option<&str>,
        project_id: Option<&str>,
    ) -> Result<UsageWindowSummary> {
        let window_ms = window_ms.max(0);
        Ok(self
            .query_usage_window(now_ms, window_ms, provider, project_id, false)?
            .into_iter()
            .next()
            .unwrap_or_else(|| UsageWindowSummary {
                window_ms,
                provider: provider.map(str::to_string),
                ..Default::default()
            }))
    }

    /// Aggregate rolling usage up to the current system timestamp.
    pub fn usage_window(
        &self,
        window_ms: i64,
        provider: Option<&str>,
        project_id: Option<&str>,
    ) -> Result<UsageWindowSummary> {
        self.usage_window_at(
            freedas_core::paths::now_ms(),
            window_ms,
            provider,
            project_id,
        )
    }

    /// Per-provider rolling usage breakdown inside `[now_ms - window_ms, now_ms]`,
    /// ordered by `(input + output) DESC, turns DESC`.
    pub fn usage_window_providers_at(
        &self,
        now_ms: i64,
        window_ms: i64,
        project_id: Option<&str>,
    ) -> Result<Vec<(String, UsageWindowSummary)>> {
        let rows = self.query_usage_window(now_ms, window_ms, None, project_id, true)?;
        Ok(rows
            .into_iter()
            .map(|summary| (summary.provider.clone().unwrap_or_default(), summary))
            .collect())
    }

    /// Per-provider rolling usage breakdown up to the current system timestamp.
    pub fn usage_window_providers(
        &self,
        window_ms: i64,
        project_id: Option<&str>,
    ) -> Result<Vec<(String, UsageWindowSummary)>> {
        self.usage_window_providers_at(freedas_core::paths::now_ms(), window_ms, project_id)
    }

    /// Tool call counts and time, honoring the same `--days`/`--project`
    /// filters as `usage_totals`.
    pub fn tool_usage_totals(
        &self,
        days: Option<i64>,
        project_id: Option<&str>,
    ) -> Result<Vec<ToolUsageTotal>> {
        let conn = self.lock();
        let mut stmt = conn.prepare_cached(
            "SELECT tool, COALESCE(SUM(calls),0), COALESCE(SUM(duration_ms),0) FROM tool_usage \
             WHERE created_at >= ?1 \
               AND (?2 IS NULL OR session_id IN (SELECT id FROM sessions WHERE project_id = ?2)) \
             GROUP BY tool ORDER BY SUM(calls) DESC",
        )?;
        let rows = stmt
            .query_map(params![days_ago(days), project_id], |r| {
                Ok(ToolUsageTotal {
                    tool: r.get(0)?,
                    calls: r.get(1)?,
                    duration_ms: r.get(2)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    pub fn add_memory(
        &self,
        scope: &str,
        project_id: Option<&str>,
        kind: &str,
        text: &str,
        confidence: f32,
    ) -> Result<String> {
        let id = format!("mem_{}", ulid::Ulid::generate());
        let now = freedas_core::paths::now_ms();
        let conn = self.lock();
        self.ensure_memories_fts_schema(&conn)?;
        conn.prepare_cached("INSERT INTO memories (id, scope, project_id, kind, text, confidence, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)")?
            .execute(params![id, scope, project_id, kind, text, confidence, now])?;
        Ok(id)
    }

    /// Backdate an imported memory row to its source date.
    pub fn set_memory_created_at(&self, id: &str, created_at: i64) -> Result<bool> {
        let conn = self.lock();
        self.ensure_memories_fts_schema(&conn)?;
        let n = conn
            .prepare_cached("UPDATE memories SET created_at = ?1 WHERE id = ?2")?
            .execute(params![created_at, id])?;
        Ok(n > 0)
    }

    /// Stored memories with their ids, newest and most confident first. The
    /// id is what `memory show` and `memory forget` take.
    pub fn list_memories(
        &self,
        project_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<(String, String, String)>> {
        let conn = self.lock();
        let mut stmt = match project_id {
            Some(_pid) => conn.prepare_cached(
                "SELECT id, kind, text FROM memories WHERE project_id = ?1 OR scope = 'user' \
                 ORDER BY confidence DESC, created_at DESC LIMIT ?2",
            )?,
            None => conn.prepare_cached(
                "SELECT id, kind, text FROM memories ORDER BY confidence DESC, created_at DESC LIMIT ?1",
            )?,
        };
        let rows = match project_id {
            Some(pid) => stmt
                .query_map(params![pid, limit_i64(limit)], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                })?
                .collect::<std::result::Result<Vec<_>, SqlError>>()?,
            None => stmt
                .query_map(params![limit_i64(limit)], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                })?
                .collect::<std::result::Result<Vec<_>, SqlError>>()?,
        };
        Ok(rows)
    }

    pub fn recall_memory(&self, project_id: Option<&str>, limit: usize) -> Result<Vec<String>> {
        let conn = self.lock();
        let rows = if let Some(pid) = project_id {
            let mut stmt = conn.prepare_cached("SELECT text FROM memories WHERE project_id = ?1 OR scope = 'user' ORDER BY confidence DESC, created_at DESC LIMIT ?2")?;
            stmt.query_map(params![pid, limit_i64(limit)], |r| r.get::<_, String>(0))?
                .collect::<std::result::Result<Vec<_>, SqlError>>()?
        } else {
            let mut stmt = conn.prepare_cached(
                "SELECT text FROM memories ORDER BY confidence DESC, created_at DESC LIMIT ?1",
            )?;
            stmt.query_map(params![limit_i64(limit)], |r| r.get::<_, String>(0))?
                .collect::<std::result::Result<Vec<_>, SqlError>>()?
        };
        Ok(rows)
    }

    /// Relevance-ranked recall: FTS5 BM25 when a query is given, confidence
    /// order otherwise. Returns (kind, text) pairs for prompt labels.
    pub fn recall_memory_fts(
        &self,
        project_id: Option<&str>,
        query: &str,
        limit: usize,
    ) -> Result<Vec<(String, String)>> {
        self.recall_memory_fts_with(project_id, query, limit, true)
    }

    fn build_fts_query(query: &str) -> String {
        let mut out = String::new();
        for (idx, tok) in query
            .split(|c: char| !c.is_alphanumeric())
            .filter(|t| t.len() > 2)
            .take(8)
            .enumerate()
        {
            if idx > 0 {
                out.push_str(" OR ");
            }
            out.push('"');
            out.push_str(tok);
            out.push('"');
        }
        out
    }

    /// Relevance-ranked recall. With `fallback` the most confident records
    /// stand in when the query matches nothing; a search wants the strict
    /// answer, because records that do not match are not results.
    pub fn recall_memory_fts_with(
        &self,
        project_id: Option<&str>,
        query: &str,
        limit: usize,
        fallback: bool,
    ) -> Result<Vec<(String, String)>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let conn = self.lock();
        let has_memories: bool = conn
            .prepare_cached("SELECT EXISTS(SELECT 1 FROM memories LIMIT 1)")?
            .query_row([], |r| r.get(0))?;
        if !has_memories {
            return Ok(Vec::new());
        }
        self.ensure_memories_fts_schema(&conn)?;
        let lim = limit_i64(limit);
        let map = |r: &rusqlite::Row<'_>| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?));
        let fts = Self::build_fts_query(query);
        if !fts.is_empty() {
            let rows = match project_id {
                Some(pid) => conn
                    .prepare_cached(
                        "SELECT m.kind, m.text FROM memories m \
                         JOIN memories_fts f ON f.rowid = m.rowid \
                         WHERE memories_fts MATCH ?1 AND (m.project_id = ?2 OR m.scope = 'user') \
                         ORDER BY bm25(memories_fts) - m.confidence * 2.0 \
                           - MAX(0.0, 1.0 - (strftime('%s', 'now') * 1000.0 - m.created_at) / 2592000000.0) \
                         LIMIT ?3",
                    )?
                    .query_map(params![fts, pid, lim], map)?
                    .collect::<std::result::Result<Vec<_>, SqlError>>()?,
                None => conn
                    .prepare_cached(
                        "SELECT m.kind, m.text FROM memories m \
                         JOIN memories_fts f ON f.rowid = m.rowid \
                         WHERE memories_fts MATCH ?1 \
                         ORDER BY bm25(memories_fts) - m.confidence * 2.0 \
                           - MAX(0.0, 1.0 - (strftime('%s', 'now') * 1000.0 - m.created_at) / 2592000000.0) \
                         LIMIT ?2",
                    )?
                    .query_map(params![fts, lim], map)?
                    .collect::<std::result::Result<Vec<_>, SqlError>>()?,
            };
            if !rows.is_empty() {
                return Ok(rows);
            }
            if !fallback {
                return Ok(Vec::new());
            }
        }
        // Fallback: most confident recent records.
        let rows = if let Some(pid) = project_id {
            let mut stmt = conn.prepare_cached(
                "SELECT kind, text FROM memories m \
                 WHERE m.project_id = ?1 OR m.scope = 'user' \
                 ORDER BY confidence DESC, created_at DESC LIMIT ?2",
            )?;
            stmt.query_map(params![pid, lim], map)?
                .collect::<std::result::Result<Vec<_>, SqlError>>()?
        } else {
            let mut stmt = conn.prepare_cached(
                "SELECT kind, text FROM memories m \
                 ORDER BY confidence DESC, created_at DESC LIMIT ?1",
            )?;
            stmt.query_map(params![lim], map)?
                .collect::<std::result::Result<Vec<_>, SqlError>>()?
        };
        Ok(rows)
    }

    /// Top user-scope records for the standing profile block.
    pub fn memory_profile(&self, limit: usize) -> Result<Vec<(String, String)>> {
        let conn = self.lock();
        let mut stmt = conn.prepare_cached(
            "SELECT kind, text FROM memories WHERE scope = 'user' ORDER BY confidence DESC, created_at DESC LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit_i64(limit)], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    /// (scope, kind, text, confidence, project_id) for one memory row.
    pub fn get_memory(&self, id: &str) -> Result<Option<MemoryRow>> {
        let conn = self.lock();
        let mut stmt = conn.prepare_cached(
            "SELECT scope, kind, text, confidence, project_id FROM memories WHERE id = ?1",
        )?;
        let mut rows = stmt.query_map(params![id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, f64>(3)?.to_string(),
                r.get::<_, Option<String>>(4)?,
            ))
        })?;
        Ok(rows.next().transpose()?)
    }

    /// Hash used for forget tombstones: normalized text so trivial edits do
    /// not defeat the tombstone.
    fn memory_hash(text: &str) -> String {
        use sha2::Digest;
        use std::fmt::Write;
        let mut hasher = sha2::Sha256::new();
        let mut first = true;
        let mut utf8 = [0u8; 4];
        for word in text.split_whitespace() {
            if !first {
                hasher.update(b" ");
            }
            first = false;
            if word.is_ascii() {
                let mut buf = [0u8; 64];
                for chunk in word.as_bytes().chunks(buf.len()) {
                    for (dst, &src) in buf.iter_mut().zip(chunk) {
                        *dst = src.to_ascii_lowercase();
                    }
                    hasher.update(&buf[..chunk.len()]);
                }
            } else {
                for ch in word.chars() {
                    for lc in ch.to_lowercase() {
                        hasher.update(lc.encode_utf8(&mut utf8).as_bytes());
                    }
                }
            }
        }
        let digest = hasher.finalize();
        let mut out = String::with_capacity(digest.len() * 2);
        for b in digest {
            let _ = write!(&mut out, "{b:02x}");
        }
        out
    }

    /// A forgotten text is permanently suppressed from distill/import.
    pub fn memory_tombstoned(&self, text: &str) -> bool {
        let conn = self.lock();
        let Ok(mut stmt) =
            conn.prepare_cached("SELECT 1 FROM memory_tombstones WHERE text_hash = ?1")
        else {
            return false;
        };
        stmt.query_row(params![Self::memory_hash(text)], |_| Ok(true))
            .optional()
            .ok()
            .flatten()
            .unwrap_or(false)
    }

    /// Deletes the row and tombstones its text so distill cannot re-learn it.
    /// Forgetting does not scrub existing transcripts or exports.
    pub fn delete_memory(&self, id: &str) -> Result<bool> {
        let conn = self.lock();
        let has_memories: bool = conn
            .prepare_cached("SELECT EXISTS(SELECT 1 FROM memories LIMIT 1)")?
            .query_row([], |r| r.get(0))?;
        if !has_memories {
            return Ok(false);
        }
        self.ensure_memories_fts_schema(&conn)?;
        if let Ok(text) = conn
            .prepare_cached("SELECT text FROM memories WHERE id = ?1")?
            .query_row(params![id], |r| r.get::<_, String>(0))
        {
            conn.prepare_cached(
                "INSERT OR IGNORE INTO memory_tombstones (text_hash, created_at) VALUES (?1, ?2)",
            )?
            .execute(params![
                Self::memory_hash(&text),
                freedas_core::paths::now_ms()
            ])?;
        }
        Ok(conn
            .prepare_cached("DELETE FROM memories WHERE id = ?1")?
            .execute(params![id])?
            > 0)
    }

    pub fn export_memory(&self) -> Result<String> {
        let conn = self.lock();
        let mut stmt =
            conn.prepare("SELECT kind, text, created_at FROM memories ORDER BY kind, created_at")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })?;
        let mut out = String::new();
        let mut cur = String::new();
        for row in rows.collect::<std::result::Result<Vec<_>, SqlError>>()? {
            if row.0 != cur {
                cur = row.0.clone();
                out.push_str(&format!("\n## {cur}\n"));
            }
            out.push_str(&format!("- {}\n", freedas_core::redact::redact(&row.1)));
        }
        Ok(out)
    }

    pub fn router_stats(&self) -> Result<Vec<RouterRow>> {
        let conn = self.lock();
        let mut stmt = conn.prepare("SELECT task_class, model, attempts, successes, failures, total_cost_usd FROM router_stats")?;
        let rows = stmt
            .query_map([], |r| {
                Ok(RouterRow {
                    task_class: r.get(0)?,
                    model: r.get(1)?,
                    attempts: r.get(2)?,
                    successes: r.get(3)?,
                    failures: r.get(4)?,
                    total_cost: r.get(5)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    /// Push an undone (message_id → post-state sha, removed rows) entry,
    /// returning the new redo row id so callers thread it instead of
    /// looking up the latest row.
    pub fn push_redo(
        &self,
        session_id: &str,
        message_id: &str,
        commit_sha: &str,
        removed: &DeletedSet,
    ) -> Result<i64> {
        check_commit_sha(commit_sha)?;
        let conn = self.lock();
        ensure_redo_table(&conn)?;
        conn.execute(
            "INSERT INTO redo_stack (session_id, message_id, commit_sha, messages_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![session_id, message_id, commit_sha, serde_json::to_string(removed)?, freedas_core::paths::now_ms()],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// Most recent redo entry for the session. Read-only: the entry is dropped
    /// by `apply_redo` only after the restore and re-insert succeed, so a
    /// failed redo can be retried.
    pub fn pop_redo(&self, session_id: &str) -> Result<Option<RedoRow>> {
        let conn = self.lock();
        ensure_redo_table(&conn)?;
        let raw: Option<(i64, String, String, String, String, i64)> = conn
            .query_row(
                "SELECT id, session_id, message_id, commit_sha, messages_json, created_at FROM redo_stack WHERE session_id = ?1 ORDER BY id DESC LIMIT 1",
                params![session_id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                    ))
                },
            )
            .optional()?;
        let Some((id, session_id, message_id, commit_sha, json, created_at)) = raw else {
            return Ok(None);
        };
        let removed = serde_json::from_str(&json).map_err(|e| {
            freedas_core::FreedasError::Other(format!("corrupt redo entry {id}: {e}"))
        })?;
        Ok(Some(RedoRow {
            id,
            session_id,
            message_id,
            commit_sha,
            removed,
            created_at,
        }))
    }

    /// Whether at least one redo entry is stored for `session_id`.
    pub fn has_redo(&self, session_id: &str) -> Result<bool> {
        let conn = self.lock();
        ensure_redo_table(&conn)?;
        let exists: i64 = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM redo_stack WHERE session_id = ?1)",
            params![session_id],
            |r| r.get(0),
        )?;
        Ok(exists != 0)
    }

    /// Restore a popped redo set and drop its entry in one transaction.
    /// `session_id` is the caller's session: the redo row must belong to it
    /// and must exist, failing closed rather than letting payload rows pick
    /// the destination session.
    pub fn apply_redo(&self, session_id: &str, redo_id: i64, removed: &DeletedSet) -> Result<()> {
        let mut conn = self.lock();
        let owner: Option<String> = conn
            .query_row(
                "SELECT session_id FROM redo_stack WHERE id = ?1",
                params![redo_id],
                |r| r.get(0),
            )
            .optional()?;
        match owner {
            Some(o) if o == session_id => {}
            Some(_) => {
                return Err(freedas_core::FreedasError::Other(format!(
                    "redo entry {redo_id} belongs to a different session"
                )));
            }
            None => {
                return Err(freedas_core::FreedasError::Other(format!(
                    "redo entry {redo_id} no longer exists"
                )));
            }
        }
        let tx = conn.transaction()?;
        insert_set(&tx, session_id, removed)?;
        tx.execute("DELETE FROM redo_stack WHERE id = ?1", params![redo_id])?;
        tx.commit()?;
        Ok(())
    }

    /// Clear a session's redo stack (a fresh message invalidates redo).
    pub fn clear_redo(&self, session_id: &str) -> Result<()> {
        let conn = self.lock();
        ensure_redo_table(&conn)?;
        conn.execute(
            "DELETE FROM redo_stack WHERE session_id = ?1",
            params![session_id],
        )?;
        Ok(())
    }

    /// Attach the rows captured by `delete_messages_from` to the redo entry
    /// created in the same transaction. The caller threads the row id
    /// returned alongside the capture; never look up the latest row here.
    /// An empty capture is a no-op: a second delete in the revert path
    /// must not blank the payload the first one stored.
    pub fn attach_redo_messages(&self, redo_id: i64, removed: &DeletedSet) -> Result<()> {
        if removed.messages.is_empty() && removed.usage.is_empty() {
            return Ok(());
        }
        let conn = self.lock();
        ensure_redo_table(&conn)?;
        conn.execute(
            "UPDATE redo_stack SET messages_json = ?2 WHERE id = ?1",
            params![redo_id, serde_json::to_string(removed)?],
        )?;
        Ok(())
    }

    /// Re-insert captured messages, their parts, and usage rows with their
    /// original ids (redo / import) into the caller's session. Payload
    /// session values are overwritten with `session_id` so a stale or
    /// foreign payload cannot scatter rows into another session.
    pub fn insert_messages(&self, session_id: &str, removed: &DeletedSet) -> Result<()> {
        if session_id.is_empty() {
            return Err(freedas_core::FreedasError::Other(
                "insert_messages requires a session id".into(),
            ));
        }
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        insert_set(&tx, session_id, removed)?;
        tx.commit()?;
        Ok(())
    }

    /// Full session row for export (`None` when the id is unknown).
    pub fn session_full(&self, id: &str) -> Result<Option<SessionFull>> {
        let conn = self.lock();
        Ok(conn
            .query_row(
                "SELECT id, project_id, parent_id, title, agent, model_provider, model_id, model_variant, workspace_id, status, archived, cwd, metadata, created_at, updated_at FROM sessions WHERE id = ?1",
                params![id],
                |r| {
                    Ok(SessionFull {
                        id: r.get(0)?,
                        project_id: r.get(1)?,
                        parent_id: r.get(2)?,
                        title: r.get(3)?,
                        agent: r.get(4)?,
                        model_provider: r.get(5)?,
                        model_id: r.get(6)?,
                        model_variant: r.get(7)?,
                        workspace_id: r.get(8)?,
                        status: r.get(9)?,
                        archived: r.get::<_, i64>(10)? != 0,
                        cwd: r.get(11)?,
                        metadata: r.get(12)?,
                        created_at: r.get(13)?,
                        updated_at: r.get(14)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn list_usage_rows(&self, session_id: &str) -> Result<Vec<UsageRecord>> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT id, session_id, workspace_id, provider, model, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, cost_usd, kind, created_at FROM usage WHERE session_id = ?1 ORDER BY created_at, rowid",
        )?;
        let rows = stmt
            .query_map(params![session_id], |r| {
                Ok(UsageRecord {
                    id: r.get(0)?,
                    session_id: r.get(1)?,
                    workspace_id: r.get(2)?,
                    provider: r.get(3)?,
                    model: r.get(4)?,
                    input_tokens: r.get(5)?,
                    output_tokens: r.get(6)?,
                    cache_read_tokens: r.get(7)?,
                    cache_write_tokens: r.get(8)?,
                    cost_usd: r.get(9)?,
                    kind: r.get(10)?,
                    created_at: r.get(11)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    pub fn list_snapshot_rows(&self, session_id: &str) -> Result<Vec<SnapshotRow>> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT id, message_id, commit_sha, created_at FROM snapshots WHERE session_id = ?1 ORDER BY created_at, rowid",
        )?;
        let rows = stmt
            .query_map(params![session_id], |r| {
                Ok(SnapshotRow {
                    id: r.get(0)?,
                    message_id: r.get(1)?,
                    commit_sha: r.get(2)?,
                    created_at: r.get(3)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    /// Add or replace one todo row of a session.
    pub fn put_todo(
        &self,
        session_id: &str,
        id: &str,
        content: &str,
        status: &str,
        priority: &str,
    ) -> Result<()> {
        self.lock().execute(
            "INSERT OR REPLACE INTO todos (session_id, id, content, status, priority) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![session_id, id, content, status, priority],
        )?;
        Ok(())
    }

    /// Remove one todo row. Returns false when the session had no such row.
    pub fn delete_todo(&self, session_id: &str, id: &str) -> Result<bool> {
        let n = self.lock().execute(
            "DELETE FROM todos WHERE session_id = ?1 AND id = ?2",
            params![session_id, id],
        )?;
        Ok(n > 0)
    }

    pub fn list_todo_rows(&self, session_id: &str) -> Result<Vec<TodoRow>> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT id, content, status, priority FROM todos WHERE session_id = ?1 ORDER BY id",
        )?;
        let rows = stmt
            .query_map(params![session_id], |r| {
                Ok(TodoRow {
                    id: r.get(0)?,
                    content: r.get(1)?,
                    status: r.get(2)?,
                    priority: r.get(3)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    pub fn list_permission_rows(&self, session_id: &str) -> Result<Vec<PermissionRow>> {
        let conn = self.lock();
        let mut stmt = conn.prepare(
            "SELECT id, action, resource, effect, scope, created_at FROM permissions WHERE session_id = ?1 ORDER BY created_at, rowid",
        )?;
        let rows = stmt
            .query_map(params![session_id], |r| {
                Ok(PermissionRow {
                    id: r.get(0)?,
                    action: r.get(1)?,
                    resource: r.get(2)?,
                    effect: r.get(3)?,
                    scope: r.get(4)?,
                    created_at: r.get(5)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
        Ok(rows)
    }

    /// Import a versioned export object: one transaction, remapping ids that
    /// collide with existing rows.
    pub fn import_session(&self, project_id: &str, v: &serde_json::Value) -> Result<ImportReport> {
        let version = v.get("version").and_then(|x| x.as_i64()).unwrap_or(0);
        if version != 1 {
            return Err(freedas_core::FreedasError::Other(format!(
                "unsupported export version {version} (expected 1)"
            )));
        }
        let session = v.get("session").unwrap_or(&serde_json::Value::Null);
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let now = freedas_core::paths::now_ms();
        let wanted = session.get("id").and_then(|x| x.as_str()).unwrap_or("");
        let session_exists =
            row_exists_cached(&tx, "SELECT 1 FROM sessions WHERE id = ?1", wanted)?;
        let mut remapped = 0usize;
        let sid = if wanted.is_empty() || session_exists {
            if !wanted.is_empty() {
                remapped += 1;
            }
            format!("ses_{}", ulid::Ulid::generate())
        } else {
            wanted.to_string()
        };
        let get = |key: &str| session.get(key).and_then(|x| x.as_str());
        // Keep the parent link only when that session exists in this database.
        let parent: Option<String> = match get("parentID") {
            Some(p) if row_exists_cached(&tx, "SELECT 1 FROM sessions WHERE id = ?1", p)? => {
                Some(p.to_string())
            }
            _ => None,
        };
        tx.execute(
            "INSERT OR REPLACE INTO sessions (id, project_id, parent_id, title, agent, model_provider, model_id, model_variant, workspace_id, status, archived, metadata, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                sid,
                project_id,
                parent,
                get("title").unwrap_or("imported"),
                get("agent").unwrap_or("build"),
                get("modelProvider"),
                get("modelId"),
                get("modelVariant"),
                get("workspaceId").or_else(|| get("workspaceID")),
                get("status").unwrap_or("idle"),
                session.get("archived").and_then(|x| x.as_bool()).unwrap_or(false) as i64,
                session.pointer("/metadata").map(|m| m.to_string()).unwrap_or_else(|| "{}".into()),
                session.get("createdAt").and_then(|x| x.as_i64()).unwrap_or(now),
                session.get("updatedAt").and_then(|x| x.as_i64()).unwrap_or(now),
            ],
        )?;
        let (mut nmsg, mut nparts, mut nusage) = (0usize, 0usize, 0usize);
        // Export ids are opaque; map them so snapshot rows and compaction
        // `keep_from_message_id` boundaries keep pointing at the imported
        // messages under possibly remapped ids.
        let msgs_arr = v
            .get("messages")
            .and_then(|x| x.as_array())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let mut mid_map: std::collections::HashMap<&str, String> =
            std::collections::HashMap::with_capacity(msgs_arr.len());
        let mut planned_msgs = Vec::with_capacity(msgs_arr.len());
        let mut seen_mids = std::collections::HashSet::with_capacity(msgs_arr.len());
        for m in msgs_arr {
            let wanted_mid = m.get("id").and_then(|x| x.as_str()).unwrap_or("");
            let mid_exists: bool = if wanted_mid.is_empty() {
                false
            } else if !seen_mids.insert(wanted_mid) {
                true
            } else {
                row_exists_cached(&tx, "SELECT 1 FROM messages WHERE id = ?1", wanted_mid)?
            };
            let mid = if wanted_mid.is_empty() || mid_exists {
                if !wanted_mid.is_empty() {
                    remapped += 1;
                }
                format!("msg_{}", ulid::Ulid::generate())
            } else {
                wanted_mid.to_string()
            };
            if !wanted_mid.is_empty() {
                mid_map.insert(wanted_mid, mid.clone());
            }
            planned_msgs.push((mid, m));
        }
        let remap_lookup: std::collections::HashMap<String, String> = mid_map
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone()))
            .collect();
        for (mid, m) in planned_msgs {
            let raw_meta = m
                .pointer("/metadata")
                .map(|x| x.to_string())
                .unwrap_or_else(|| "{}".into());
            let remapped_meta = remap_compaction_metadata(&raw_meta, &remap_lookup);
            tx.prepare_cached(
                "INSERT OR REPLACE INTO messages (id, session_id, role, model, usage, error, metadata, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?
            .execute(params![
                mid,
                sid,
                m.get("role").and_then(|x| x.as_str()).unwrap_or("user"),
                m.get("model").map(|x| x.to_string()),
                m.get("usage").map(|x| x.to_string()),
                m.get("error").map(|x| x.to_string()),
                remapped_meta.as_ref(),
                m.get("createdAt").and_then(|x| x.as_i64()).unwrap_or(now),
            ])?;
            nmsg += 1;
            for p in m
                .get("parts")
                .and_then(|x| x.as_array())
                .map(Vec::as_slice)
                .unwrap_or(&[])
            {
                let wanted_pid = p.get("id").and_then(|x| x.as_str()).unwrap_or("");
                let pid_exists =
                    row_exists_cached(&tx, "SELECT 1 FROM parts WHERE id = ?1", wanted_pid)?;
                let pid = if wanted_pid.is_empty() || pid_exists {
                    if !wanted_pid.is_empty() {
                        remapped += 1;
                    }
                    format!("prt_{}", ulid::Ulid::generate())
                } else {
                    wanted_pid.to_string()
                };
                tx.prepare_cached(
                    "INSERT OR REPLACE INTO parts (id, session_id, message_id, idx, kind, data, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                )?
                .execute(params![
                    pid,
                    sid,
                    mid,
                    p.get("idx").and_then(|x| x.as_i64()).unwrap_or(0),
                    p.get("kind").and_then(|x| x.as_str()).unwrap_or("text"),
                    p.get("data").map(|x| x.to_string()).unwrap_or_else(|| "{}".into()),
                    p.get("createdAt").and_then(|x| x.as_i64()).unwrap_or(now),
                ])?;
                nparts += 1;
            }
        }
        for u in v
            .get("usage")
            .and_then(|x| x.as_array())
            .map(Vec::as_slice)
            .unwrap_or(&[])
        {
            let wanted = u.get("id").and_then(|x| x.as_str()).unwrap_or("");
            let exists = row_exists_cached(&tx, "SELECT 1 FROM usage WHERE id = ?1", wanted)?;
            let uid = if wanted.is_empty() || exists {
                if !wanted.is_empty() {
                    remapped += 1;
                }
                format!("usg_{}", ulid::Ulid::generate())
            } else {
                wanted.to_string()
            };
            tx.prepare_cached(
                "INSERT OR REPLACE INTO usage (id, session_id, workspace_id, provider, model, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, cost_usd, kind, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            )?
            .execute(params![
                uid,
                sid,
                u.get("workspaceId").or_else(|| u.get("workspaceID")).and_then(|x| x.as_str()),
                u.get("provider").and_then(|x| x.as_str()).unwrap_or("unknown"),
                u.get("model").and_then(|x| x.as_str()).unwrap_or("unknown"),
                u.get("inputTokens").and_then(|x| x.as_i64()).unwrap_or(0),
                u.get("outputTokens").and_then(|x| x.as_i64()).unwrap_or(0),
                u.get("cacheReadTokens").and_then(|x| x.as_i64()).unwrap_or(0),
                u.get("cacheWriteTokens").and_then(|x| x.as_i64()).unwrap_or(0),
                u.get("costUSD").and_then(|x| x.as_f64()).unwrap_or(0.0),
                u.get("kind").and_then(|x| x.as_str()).unwrap_or("primary"),
                u.get("createdAt").and_then(|x| x.as_i64()).unwrap_or(now),
            ])?;
            nusage += 1;
        }
        for s in v
            .get("snapshots")
            .and_then(|x| x.as_array())
            .map(Vec::as_slice)
            .unwrap_or(&[])
        {
            let wanted = s.get("id").and_then(|x| x.as_str()).unwrap_or("");
            let exists = row_exists_cached(&tx, "SELECT 1 FROM snapshots WHERE id = ?1", wanted)?;
            let snapshot_id = if wanted.is_empty() || exists {
                if !wanted.is_empty() {
                    remapped += 1;
                }
                format!("snp_{}", ulid::Ulid::generate())
            } else {
                wanted.to_string()
            };
            let message_id = s
                .get("messageID")
                .and_then(|x| x.as_str())
                .map(|m| mid_map.get(m).map(String::as_str).unwrap_or(m))
                .unwrap_or_default();
            // Snapshot SHAs become `git` arguments during undo/redo; reject
            // anything that is not a short or full lowercase hex object name.
            let commit_sha = s.get("commitSha").and_then(|x| x.as_str()).unwrap_or("");
            if !is_valid_commit_sha(commit_sha) {
                return Err(freedas_core::FreedasError::Other(format!(
                    "invalid snapshots[].commitSha {commit_sha:?}: expected ^[0-9a-f]{{4,64}}$"
                )));
            }
            tx.prepare_cached(
                "INSERT OR REPLACE INTO snapshots (id, session_id, message_id, commit_sha, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            )?
            .execute(params![
                snapshot_id,
                sid,
                message_id,
                commit_sha,
                s.get("createdAt").and_then(|x| x.as_i64()).unwrap_or(now),
            ])?;
        }
        for t in v
            .get("todos")
            .and_then(|x| x.as_array())
            .map(Vec::as_slice)
            .unwrap_or(&[])
        {
            let id = match t.get("id").and_then(|x| x.as_str()) {
                Some(id) if !id.is_empty() => id.to_string(),
                _ => format!("todo_{}", ulid::Ulid::generate()),
            };
            tx.prepare_cached(
                "INSERT OR REPLACE INTO todos (session_id, id, content, status, priority) VALUES (?1, ?2, ?3, ?4, ?5)",
            )?
            .execute(params![
                sid,
                id,
                t.get("content").and_then(|x| x.as_str()).unwrap_or(""),
                t.get("status").and_then(|x| x.as_str()).unwrap_or("pending"),
                t.get("priority").and_then(|x| x.as_str()).unwrap_or("medium"),
            ])?;
        }
        for p in v
            .get("permissions")
            .and_then(|x| x.as_array())
            .map(Vec::as_slice)
            .unwrap_or(&[])
        {
            // Session-scoped rows are recreated under the new session id; global
            // rows (no session) are skipped because they are not part of the export.
            let scope = p.get("scope").and_then(|x| x.as_str()).unwrap_or("session");
            if scope != "session" {
                continue;
            }
            let wanted = p.get("id").and_then(|x| x.as_str()).unwrap_or("");
            let exists = row_exists_cached(&tx, "SELECT 1 FROM permissions WHERE id = ?1", wanted)?;
            let pid_out = if wanted.is_empty() || exists {
                if !wanted.is_empty() {
                    remapped += 1;
                }
                format!("prm_{}", ulid::Ulid::generate())
            } else {
                wanted.to_string()
            };
            tx.prepare_cached(
                "INSERT OR REPLACE INTO permissions (id, session_id, action, resource, effect, scope, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?
            .execute(params![
                pid_out,
                sid,
                p.get("action").and_then(|x| x.as_str()).unwrap_or("read"),
                p.get("resource").and_then(|x| x.as_str()).unwrap_or("*"),
                p.get("effect").and_then(|x| x.as_str()).unwrap_or("allow"),
                scope,
                p.get("createdAt").and_then(|x| x.as_i64()).unwrap_or(now),
            ])?;
        }
        tx.commit()?;
        Ok(ImportReport {
            session_id: sid,
            messages: nmsg,
            parts: nparts,
            usage: nusage,
            remapped,
        })
    }
}

fn row_exists_cached(conn: &Connection, sql: &str, id: &str) -> Result<bool> {
    if id.is_empty() {
        return Ok(false);
    }
    let mut stmt = conn.prepare_cached(sql)?;
    Ok(stmt
        .query_row(params![id], |_| Ok(true))
        .optional()?
        .unwrap_or(false))
}

/// Read the rows a revert removes, beginning at `message_id`. `created_at`
/// ties are broken by `rowid` so `delete_captured` removes exactly these rows.
fn capture_from(
    tx: &rusqlite::Transaction<'_>,
    session_id: &str,
    message_id: &str,
) -> Result<(DeletedSet, (i64, i64))> {
    let (at, rowid): (i64, i64) = tx.query_row(
        "SELECT created_at, rowid FROM messages WHERE id = ?1 AND session_id = ?2",
        params![message_id, session_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let mut messages: Vec<MessageRecord> = {
        let mut stmt = tx.prepare(
            "SELECT id, session_id, role, model, usage, error, metadata, created_at FROM messages \
             WHERE session_id = ?1 AND (created_at > ?2 OR (created_at = ?2 AND rowid >= ?3)) \
             ORDER BY created_at, rowid",
        )?;
        stmt.query_map(params![session_id, at, rowid], |r| {
            Ok(MessageRecord {
                id: r.get(0)?,
                session_id: r.get(1)?,
                role: r.get(2)?,
                model: r.get(3)?,
                usage: r.get(4)?,
                error: r.get(5)?,
                metadata: r.get(6)?,
                created_at: r.get(7)?,
                parts: Vec::new(),
            })
        })?
        .collect::<std::result::Result<Vec<_>, SqlError>>()?
    };
    for m in &mut messages {
        let mut stmt = tx.prepare(
            "SELECT id, session_id, message_id, idx, kind, data, created_at FROM parts WHERE message_id = ?1 ORDER BY idx",
        )?;
        m.parts = stmt
            .query_map(params![m.id], |r| {
                Ok(PartRecord {
                    id: r.get(0)?,
                    session_id: r.get(1)?,
                    message_id: r.get(2)?,
                    idx: r.get(3)?,
                    kind: r.get(4)?,
                    data: r.get(5)?,
                    created_at: r.get(6)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, SqlError>>()?;
    }
    // Usage rows carry no message id, so they are captured by time alone.
    // The boundary's rowid belongs to the messages table and must not be
    // compared against the usage table's own rowid space: that dropped the
    // usage of a removed turn (or kept the usage of one that stayed).
    let usage: Vec<UsageRecord> = {
        let mut stmt = tx.prepare(
            "SELECT id, session_id, workspace_id, provider, model, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, cost_usd, kind, created_at FROM usage WHERE session_id = ?1 AND created_at >= ?2 ORDER BY created_at, rowid",
        )?;
        stmt.query_map(params![session_id, at], |r| {
            Ok(UsageRecord {
                id: r.get(0)?,
                session_id: r.get(1)?,
                workspace_id: r.get(2)?,
                provider: r.get(3)?,
                model: r.get(4)?,
                input_tokens: r.get(5)?,
                output_tokens: r.get(6)?,
                cache_read_tokens: r.get(7)?,
                cache_write_tokens: r.get(8)?,
                cost_usd: r.get(9)?,
                kind: r.get(10)?,
                created_at: r.get(11)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, SqlError>>()?
    };
    Ok((DeletedSet { messages, usage }, (at, rowid)))
}

fn delete_captured(
    tx: &rusqlite::Transaction<'_>,
    session_id: &str,
    (at, rowid): (i64, i64),
    removed: &DeletedSet,
) -> Result<()> {
    tx.execute(
        "DELETE FROM messages WHERE session_id = ?1 AND (created_at > ?2 OR (created_at = ?2 AND rowid >= ?3))",
        params![session_id, at, rowid],
    )?;
    // Usage rows carry no message id, so delete exactly the captured ids: a
    // timestamp-only window would also drop usage belonging to the last kept
    // message when timestamps tie.
    if !removed.usage.is_empty() {
        let placeholders = removed
            .usage
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(",");
        let sql = format!("DELETE FROM usage WHERE id IN ({placeholders})");
        tx.execute(
            &sql,
            rusqlite::params_from_iter(removed.usage.iter().map(|u| u.id.as_str())),
        )?;
    }
    // Snapshots point at the removed messages; without this they dangle and a
    // later undo/redo would restore against a commit that no longer exists.
    if !removed.messages.is_empty() {
        let placeholders = removed
            .messages
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(",");
        let sql = format!(
            "DELETE FROM snapshots WHERE session_id = ?1 AND message_id IN ({placeholders})"
        );
        let mut p: Vec<&str> = vec![session_id];
        p.extend(removed.messages.iter().map(|m| m.id.as_str()));
        tx.execute(&sql, rusqlite::params_from_iter(p))?;
    }
    Ok(())
}

/// Re-insert a captured set inside an open transaction. The caller session wins:
/// payload `session_id` values are overwritten so a stale or cross-session
/// payload cannot scatter rows into another session.
fn insert_set(
    tx: &rusqlite::Transaction<'_>,
    session_id: &str,
    removed: &DeletedSet,
) -> Result<()> {
    for m in &removed.messages {
        debug_assert_eq!(
            m.session_id, session_id,
            "message payload session must match caller session"
        );
        tx.execute(
            "INSERT OR REPLACE INTO messages (id, session_id, role, model, usage, error, metadata, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![m.id, session_id, m.role, m.model, m.usage, m.error, m.metadata, m.created_at],
        )?;
        for p in &m.parts {
            debug_assert_eq!(
                p.session_id, session_id,
                "part payload session must match caller session"
            );
            debug_assert_eq!(
                p.message_id, m.id,
                "part payload message must match its message"
            );
            tx.execute(
                "INSERT OR REPLACE INTO parts (id, session_id, message_id, idx, kind, data, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![p.id, session_id, p.message_id, p.idx, p.kind, p.data, p.created_at],
            )?;
        }
    }
    for u in &removed.usage {
        debug_assert!(
            u.session_id.as_deref().unwrap_or(session_id) == session_id,
            "usage payload session must match caller session"
        );
        tx.execute(
            "INSERT OR REPLACE INTO usage (id, session_id, workspace_id, provider, model, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, cost_usd, kind, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![u.id, session_id, u.workspace_id, u.provider, u.model, u.input_tokens, u.output_tokens, u.cache_read_tokens, u.cache_write_tokens, u.cost_usd, u.kind, u.created_at],
        )?;
    }
    Ok(())
}

/// `redo_stack` predates the capture columns on some installs; recreate it
/// (a pending redo is transient) when the old shape is found.
fn ensure_redo_table(conn: &Connection) -> Result<()> {
    let mut cols: Vec<String> = Vec::new();
    if let Ok(mut stmt) = conn.prepare("PRAGMA table_info(redo_stack)")
        && let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(1))
    {
        cols = rows.flatten().collect();
    }
    if !cols.is_empty() && !cols.iter().any(|c| c == "messages_json") {
        conn.execute("DROP TABLE redo_stack", [])?;
    }
    conn.execute(
        "CREATE TABLE IF NOT EXISTS redo_stack (id INTEGER PRIMARY KEY AUTOINCREMENT, session_id TEXT NOT NULL, message_id TEXT NOT NULL, commit_sha TEXT NOT NULL, messages_json TEXT NOT NULL DEFAULT '{}', created_at INTEGER NOT NULL)",
        [],
    )?;
    // The legacy drop above also drops the index; recreate it.
    conn.execute(
        "CREATE INDEX IF NOT EXISTS redo_stack_session ON redo_stack(session_id)",
        [],
    )?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct SessionRow {
    pub id: String,
    pub title: String,
    pub agent: String,
    pub status: String,
    pub parent_id: Option<String>,
    pub archived: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PromptHistoryRow {
    pub id: i64,
    pub project_id: Option<String>,
    pub cwd: String,
    pub prompt_text: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum SessionScope {
    /// Sessions matching a working directory (`sessions.cwd`, falling back to `projects.root`).
    Cwd(String),
    /// Sessions belonging to a specific project/repo id.
    Project(String),
    /// Sessions across all projects and directories.
    #[default]
    All,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SessionOrder {
    #[default]
    UpdatedDesc,
    CreatedDesc,
}

#[derive(Debug, Clone)]
pub struct SessionListFilter {
    pub scope: SessionScope,
    pub include_archived: bool,
    pub only_archived: bool,
    pub include_non_interactive: bool,
    pub search: Option<String>,
    pub limit: usize,
    pub offset: usize,
}

impl Default for SessionListFilter {
    fn default() -> Self {
        Self {
            scope: SessionScope::All,
            include_archived: false,
            only_archived: false,
            include_non_interactive: false,
            search: None,
            limit: 50,
            offset: 0,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SessionSummary {
    pub id: String,
    pub project_id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub agent: String,
    pub status: String,
    pub cwd: String,
    pub project_root: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub git_branch: Option<String>,
    pub model: Option<String>,
    pub model_provider: Option<String>,
    pub model_id: Option<String>,
    pub model_variant: Option<String>,
    pub archived: bool,
    pub interactive: bool,
    pub message_count: usize,
    pub last_user_preview: Option<String>,
    pub last_assistant_preview: Option<String>,
    pub preview: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone)]
pub struct MessageRow {
    pub id: String,
    pub role: String,
    pub model: Option<String>,
    pub usage: Option<String>,
    pub error: Option<String>,
    pub metadata: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PartRecord {
    pub id: String,
    pub session_id: String,
    pub message_id: String,
    pub idx: i64,
    pub kind: String,
    pub data: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MessageRecord {
    pub id: String,
    pub session_id: String,
    pub role: String,
    pub model: Option<String>,
    pub usage: Option<String>,
    pub error: Option<String>,
    pub metadata: String,
    pub created_at: i64,
    pub parts: Vec<PartRecord>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct UsageRecord {
    pub id: String,
    pub session_id: Option<String>,
    pub workspace_id: Option<String>,
    pub provider: String,
    pub model: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cache_read_tokens: i64,
    pub cache_write_tokens: i64,
    pub cost_usd: f64,
    pub kind: String,
    pub created_at: i64,
}

/// Rows removed by an undo: restored verbatim by redo.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DeletedSet {
    pub messages: Vec<MessageRecord>,
    #[serde(default)]
    pub usage: Vec<UsageRecord>,
}

#[derive(Debug, Clone)]
pub struct RedoRow {
    pub id: i64,
    pub session_id: String,
    pub message_id: String,
    pub commit_sha: String,
    pub removed: DeletedSet,
    pub created_at: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SessionFull {
    pub id: String,
    pub project_id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub agent: String,
    pub model_provider: Option<String>,
    pub model_id: Option<String>,
    pub model_variant: Option<String>,
    pub workspace_id: Option<String>,
    pub status: String,
    pub archived: bool,
    pub cwd: Option<String>,
    pub metadata: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SnapshotRow {
    pub id: String,
    pub message_id: String,
    pub commit_sha: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TodoRow {
    pub id: String,
    pub content: String,
    pub status: String,
    pub priority: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PermissionRow {
    pub id: String,
    pub action: String,
    pub resource: String,
    pub effect: String,
    pub scope: String,
    pub created_at: i64,
}

#[derive(Debug, Clone)]
pub struct ImportReport {
    pub session_id: String,
    pub messages: usize,
    pub parts: usize,
    pub usage: usize,
    pub remapped: usize,
}

#[derive(Debug, Clone)]
pub struct PartRow {
    pub id: String,
    pub idx: i64,
    pub kind: String,
    pub data: String,
    pub created_at: i64,
}

#[derive(Debug, Clone)]
pub struct UsageTotal {
    pub provider: String,
    pub model: String,
    pub input: i64,
    pub output: i64,
    pub cache_read: i64,
    pub cost: f64,
    pub calls: i64,
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct UsageWindowSummary {
    pub window_ms: i64,
    pub provider: Option<String>,
    pub turns: u64,
    pub input: u64,
    pub output: u64,
    pub cache_read: u64,
    pub cost: f64,
    pub oldest_at_ms: Option<i64>,
}

impl UsageWindowSummary {
    /// Total non-cached tokens (`input + output`) consumed in this window.
    pub fn tokens(&self) -> u64 {
        self.input.saturating_add(self.output)
    }

    /// Milliseconds until the oldest recorded turn rolls out of the window.
    pub fn resets_in_ms(&self, now_ms: i64) -> Option<i64> {
        if self.turns == 0 {
            return None;
        }
        self.oldest_at_ms.map(|oldest| {
            oldest
                .saturating_add(self.window_ms)
                .saturating_sub(now_ms)
                .max(0)
        })
    }
}

#[derive(Debug, Clone)]
pub struct ToolUsageTotal {
    pub tool: String,
    pub calls: i64,
    pub duration_ms: i64,
}

#[derive(Debug, Clone)]
pub struct RouterRow {
    pub task_class: String,
    pub model: String,
    pub attempts: i64,
    pub successes: i64,
    pub failures: i64,
    pub total_cost: f64,
}

// ── Session export ──────────────────────────────────────────────

pub fn export_session(
    d: &Db,
    paths: &freedas_core::paths::Paths,
    project_root: &std::path::Path,
    id: Option<&str>,
    sanitize: bool,
    format: &str,
) -> crate::Result<String> {
    let pid = d.ensure_project(project_root)?;
    let sid = match id {
        Some(v) if !v.is_empty() && v != "latest" => v.to_string(),
        _ => d
            .list_sessions(&pid, 1)?
            .first()
            .map(|s| s.id.clone())
            .unwrap_or_default(),
    };
    if sid.is_empty() {
        return Err(freedas_core::FreedasError::Other(
            "no sessions to export".into(),
        ));
    }
    let session = d
        .session_full(&sid)?
        .filter(|s| s.project_id == pid)
        .ok_or_else(|| freedas_core::FreedasError::Other(format!("session {sid} not found")))?;
    let messages = d.list_messages(&sid)?;
    let parts_by_msg = d.list_parts_for_session(&sid)?;
    let usage = d.list_usage_rows(&sid)?;
    if format == "markdown" {
        use std::fmt::Write as _;
        let mut md = format!(
            "# {}\n\n- id: {}\n- agent: {}\n- status: {}\n- created: {}\n\n",
            session.title, session.id, session.agent, session.status, session.created_at
        );
        for m in &messages {
            let _ = write!(&mut md, "## {}\n\n", m.role);
            for p in parts_by_msg.get(&m.id).map(Vec::as_slice).unwrap_or(&[]) {
                match p.kind.as_str() {
                    "text" | "reasoning" => {
                        if let Some(t) = session_ops::extract_json_str_field(&p.data, "text") {
                            md.push_str(t.as_ref());
                            md.push_str("\n\n");
                        }
                    }
                    "tool" => {
                        let data: serde_json::Value =
                            serde_json::from_str(&p.data).unwrap_or_default();
                        let _ = write!(&mut md, "```json\n{data}\n```\n\n");
                    }
                    "compaction" => {
                        if let Some(s) = session_ops::extract_json_str_field(&p.data, "summary") {
                            let _ = write!(&mut md, "> compaction: {s}\n\n");
                        }
                    }
                    _ => {}
                }
            }
        }
        if !usage.is_empty() {
            md.push_str("## Usage\n\n");
            for u in &usage {
                let _ = writeln!(
                    &mut md,
                    "- {} / {}: in {} out {} cost ${:.4}",
                    u.provider, u.model, u.input_tokens, u.output_tokens, u.cost_usd
                );
            }
        }
        if sanitize {
            let redacted = freedas_core::redact::redact_cow(&md);
            let home = paths.home.to_string_lossy();
            return Ok(match scrub_text_cow(redacted.as_ref(), &home) {
                std::borrow::Cow::Owned(cleaned) => cleaned,
                std::borrow::Cow::Borrowed(_) => match redacted {
                    std::borrow::Cow::Owned(r) => r,
                    std::borrow::Cow::Borrowed(_) => md,
                },
            });
        }
        return Ok(md);
    }
    let mut msgs = Vec::with_capacity(messages.len());
    for m in &messages {
        let parts = parts_by_msg
            .get(&m.id)
            .map(|list| {
                list.iter()
                    .map(|p| {
                        serde_json::json!({
                            "id": p.id,
                            "idx": p.idx,
                            "kind": p.kind,
                            "data": serde_json::from_str::<serde_json::Value>(&p.data).unwrap_or_default(),
                            "createdAt": p.created_at,
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        msgs.push(serde_json::json!({
            "id": m.id,
            "role": m.role,
            "model": m.model.as_deref().and_then(|t| serde_json::from_str::<serde_json::Value>(t).ok()),
            "usage": m.usage.as_deref().and_then(|t| serde_json::from_str::<serde_json::Value>(t).ok()),
            "error": m.error.as_deref().and_then(|t| serde_json::from_str::<serde_json::Value>(t).ok()),
            "metadata": serde_json::from_str::<serde_json::Value>(&m.metadata).unwrap_or_default(),
            "createdAt": m.created_at,
            "parts": parts,
        }));
    }
    let snapshots = d.list_snapshot_rows(&sid)?;
    let todos = d.list_todo_rows(&sid)?;
    let permissions = d.list_permission_rows(&sid)?;
    let mut out = serde_json::json!({
        "version": 1,
        "session": {
            "id": session.id,
            "projectID": session.project_id,
            "parentID": session.parent_id,
            "title": session.title,
            "agent": session.agent,
            "modelProvider": session.model_provider,
            "modelId": session.model_id,
            "modelVariant": session.model_variant,
            "workspaceID": session.workspace_id,
            "status": session.status,
            "archived": session.archived,
            "metadata": serde_json::from_str::<serde_json::Value>(&session.metadata).unwrap_or_default(),
            "createdAt": session.created_at,
            "updatedAt": session.updated_at,
        },
        "messages": msgs,
        "usage": usage.iter().map(|u| serde_json::json!({
            "id": u.id,
            "workspaceID": u.workspace_id,
            "provider": u.provider,
            "model": u.model,
            "inputTokens": u.input_tokens,
            "outputTokens": u.output_tokens,
            "cacheReadTokens": u.cache_read_tokens,
            "cacheWriteTokens": u.cache_write_tokens,
            "costUSD": u.cost_usd,
            "kind": u.kind,
            "createdAt": u.created_at,
        })).collect::<Vec<_>>(),
        "snapshots": snapshots.iter().map(|s| serde_json::json!({
            "id": s.id, "messageID": s.message_id, "commitSha": s.commit_sha, "createdAt": s.created_at,
        })).collect::<Vec<_>>(),
        "todos": todos.iter().map(|t| serde_json::json!({
            "id": t.id, "content": t.content, "status": t.status, "priority": t.priority,
        })).collect::<Vec<_>>(),
        "permissions": permissions.iter().map(|p| serde_json::json!({
            "id": p.id, "action": p.action, "resource": p.resource,
            "effect": p.effect, "scope": p.scope, "createdAt": p.created_at,
        })).collect::<Vec<_>>(),
    });
    if sanitize {
        sanitize_value(&mut out, &paths.home);
    }
    Ok(serde_json::to_string_pretty(&out)?)
}

/// Redact secrets, the home prefix, and obvious `KEY=value` environment lines.
pub fn sanitize_value(value: &mut serde_json::Value, home: &std::path::Path) {
    freedas_core::redact::redact_value_in_place(value);
    scrub_value(value, &home.to_string_lossy());
}

pub fn scrub_value(value: &mut serde_json::Value, home: &str) {
    match value {
        serde_json::Value::String(s) => {
            if let std::borrow::Cow::Owned(next) = scrub_text_cow(s, home) {
                *s = next;
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(|v| scrub_value(v, home)),
        serde_json::Value::Object(o) => o.values_mut().for_each(|v| scrub_value(v, home)),
        _ => {}
    }
}

pub fn scrub_text_cow<'a>(text: &'a str, home: &str) -> std::borrow::Cow<'a, str> {
    if home.is_empty() || !text.contains(home) {
        return scrub_env_assignments_cow(text);
    }
    let replaced = text.replace(home, "~");
    match scrub_env_assignments_cow(&replaced) {
        std::borrow::Cow::Owned(cleaned) => std::borrow::Cow::Owned(cleaned),
        std::borrow::Cow::Borrowed(_) => std::borrow::Cow::Owned(replaced),
    }
}

pub fn scrub_text(text: &str, home: &str) -> String {
    scrub_text_cow(text, home).into_owned()
}

/// A key that names a credential: an environment variable shape (`API_KEY`,
/// `DB_PASSWORD`) with a sensitive word in it.
fn sensitive_env_key(key: &str) -> bool {
    let shaped = key.contains('_') || !key.bytes().any(|b| b.is_ascii_lowercase());
    shaped
        && ["key", "secret", "token", "password", "passwd", "credential"]
            .iter()
            .any(|w| freedas_core::contains_ascii_ci(key, w))
}

fn scrub_env_line_parts(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim_start();
    let eq = trimmed.find('=')?;
    let key = &trimmed[..eq];
    let value = &trimmed[eq + 1..];
    let env_like = !key.is_empty()
        && !value.is_empty()
        && !value.contains(char::is_whitespace)
        && key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        && key
            .bytes()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_');
    // Only a value that looks like a secret is redacted: an ordinary
    // `registry=https://…` line is not one, and dropping it would
    // quietly lose content from every export.
    if env_like
        && (sensitive_env_key(key)
            || !matches!(
                freedas_core::redact::redact_cow(value),
                std::borrow::Cow::Borrowed(_)
            ))
    {
        let indent = &line[..line.len() - trimmed.len()];
        Some((indent, key))
    } else {
        None
    }
}

pub fn scrub_env_assignments_cow<'a>(text: &'a str) -> std::borrow::Cow<'a, str> {
    let mut out: Option<String> = None;
    let mut byte_pos = 0usize;
    for seg in text.split_inclusive('\n') {
        let (line, nl) = match seg.strip_suffix('\n') {
            Some(l) => (l, "\n"),
            None => (seg, ""),
        };
        if let Some((indent, key)) = scrub_env_line_parts(line) {
            let buf = out.get_or_insert_with(|| {
                let mut s = String::with_capacity(text.len());
                s.push_str(&text[..byte_pos]);
                s
            });
            buf.push_str(indent);
            buf.push_str(key);
            buf.push_str("=[REDACTED]");
            buf.push_str(nl);
        } else if let Some(buf) = out.as_mut() {
            buf.push_str(seg);
        }
        byte_pos += seg.len();
    }
    match out {
        Some(s) => std::borrow::Cow::Owned(s),
        None => std::borrow::Cow::Borrowed(text),
    }
}

pub fn scrub_env_assignments(text: &str) -> String {
    scrub_env_assignments_cow(text).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delete_and_reinsert_preserves_messages_parts_usage() {
        let db = Db::memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let sid = db.create_session(&pid, "build", "t", None).unwrap();
        let mid = db
            .add_message(&sid, "assistant", &serde_json::json!({"router": {}}))
            .unwrap();
        db.add_part(&sid, &mid, 0, "text", &serde_json::json!({"text": "hi"}))
            .unwrap();
        db.record_usage(Some(&sid), "fake", "fake-1", 1, 2, 0, 0, 0.01, "primary")
            .unwrap();
        let (removed, _) = db.delete_messages_from(&sid, &mid, "abc123").unwrap();
        assert_eq!(removed.messages.len(), 1);
        assert_eq!(removed.messages[0].parts.len(), 1);
        assert_eq!(removed.usage.len(), 1);
        assert!(db.list_messages(&sid).unwrap().is_empty());
        assert!(db.list_usage_rows(&sid).unwrap().is_empty());
        db.insert_messages(&sid, &removed).unwrap();
        assert_eq!(db.list_messages(&sid).unwrap().len(), 1);
        assert_eq!(db.list_parts(&sid, &mid).unwrap().len(), 1);
        assert_eq!(db.list_usage_rows(&sid).unwrap().len(), 1);
    }

    #[test]
    fn redo_stack_roundtrip() {
        let db = Db::memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let sid = db.create_session(&pid, "build", "t", None).unwrap();
        let mid = db
            .add_message(&sid, "assistant", &serde_json::json!({}))
            .unwrap();
        assert!(!db.has_redo(&sid).unwrap());
        let (removed, redo_id) = db.delete_messages_from(&sid, &mid, "abc123").unwrap();
        assert!(db.has_redo(&sid).unwrap());
        // The redo entry is created in the delete transaction; the threaded id
        // points at the same row `pop_redo` returns.
        let row = db.pop_redo(&sid).unwrap().expect("redo row");
        assert_eq!(row.id, redo_id);
        assert_eq!(removed.messages.len(), 1);
        assert_eq!(row.commit_sha, "abc123");
        assert_eq!(row.removed.messages.len(), 1);
        // A pop is read-only so a failed redo can be retried.
        assert!(db.pop_redo(&sid).unwrap().is_some());
        db.apply_redo(&sid, row.id, &row.removed).unwrap();
        assert!(db.pop_redo(&sid).unwrap().is_none());
        assert!(!db.has_redo(&sid).unwrap());
    }

    #[test]
    fn migration_and_session_roundtrip() {
        let db = Db::memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let sid = db.create_session(&pid, "build", "t", None).unwrap();
        assert!(sid.starts_with("ses_"));
        let rows = db.list_sessions(&pid, 10).unwrap();
        assert_eq!(rows.len(), 1);
        let mid = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(&sid, &mid, 0, "text", &serde_json::json!({"text": "hi"}))
            .unwrap();
        let parts = db.list_parts(&sid, &mid).unwrap();
        assert_eq!(parts.len(), 1);
    }

    /// Build a session with one message, one part, and one usage row.
    fn seeded(db: &Db) -> (tempfile::TempDir, String, String, String) {
        let dir = tempfile::tempdir().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let sid = db.create_session(&pid, "build", "t", None).unwrap();
        let mid = db
            .add_message(&sid, "assistant", &serde_json::json!({}))
            .unwrap();
        db.add_part(&sid, &mid, 0, "text", &serde_json::json!({"text": "hi"}))
            .unwrap();
        db.record_usage(Some(&sid), "fake", "fake-1", 1, 2, 0, 0, 0.01, "primary")
            .unwrap();
        (dir, pid, sid, mid)
    }

    #[test]
    fn undo_messages_moves_delete_and_redo_entry_together() {
        let db = Db::memory().unwrap();
        let (_dir, _pid, sid, mid) = seeded(&db);
        // An unknown boundary fails before anything is removed.
        assert!(db.undo_messages(&sid, "msg_missing", "abc123").is_err());
        // A malformed sha is rejected before anything is captured.
        assert!(db.undo_messages(&sid, &mid, "not a sha!").is_err());
        assert_eq!(db.list_messages(&sid).unwrap().len(), 1);
        let (removed, redo_id) = db.undo_messages(&sid, &mid, "abc123").unwrap();
        assert_eq!(removed.messages.len(), 1);
        assert_eq!(removed.messages[0].parts.len(), 1);
        assert!(db.list_messages(&sid).unwrap().is_empty());
        assert!(db.list_usage_rows(&sid).unwrap().is_empty());
        let row = db.pop_redo(&sid).unwrap().expect("redo entry");
        assert_eq!(row.id, redo_id);
        assert_eq!(row.commit_sha, "abc123");
    }

    #[test]
    fn attached_empty_capture_keeps_the_stored_redo_payload() {
        let db = Db::memory().unwrap();
        let (_dir, _pid, sid, mid) = seeded(&db);
        let (removed, redo_id) = db.delete_messages_from(&sid, &mid, "abc123").unwrap();
        assert_eq!(removed.messages.len(), 1);
        db.attach_redo_messages(redo_id, &DeletedSet::default())
            .unwrap();
        assert_eq!(
            db.pop_redo(&sid).unwrap().unwrap().removed.messages.len(),
            1
        );
    }

    #[test]
    fn corrupt_redo_payload_errors_and_keeps_the_entry() {
        let db = Db::memory().unwrap();
        let (_dir, _pid, sid, mid) = seeded(&db);
        let (_removed, _redo_id) = db.delete_messages_from(&sid, &mid, "abc123").unwrap();
        db.lock()
            .execute("UPDATE redo_stack SET messages_json = 'not json'", [])
            .unwrap();
        assert!(db.pop_redo(&sid).is_err());
        let count: i64 = db
            .lock()
            .query_row("SELECT COUNT(*) FROM redo_stack", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn message_boundary_breaks_created_at_ties_by_rowid() {
        let db = Db::memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let sid = db.create_session(&pid, "build", "t", None).unwrap();
        let first = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        let second = db
            .add_message(&sid, "assistant", &serde_json::json!({}))
            .unwrap();
        db.lock()
            .execute("UPDATE messages SET created_at = 7", [])
            .unwrap();
        let (removed, _) = db.delete_messages_from(&sid, &second, "abc123").unwrap();
        assert_eq!(removed.messages.len(), 1);
        assert_eq!(removed.messages[0].id, second);
        let left = db.list_messages(&sid).unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].id, first);
    }

    #[test]
    fn usage_filters_apply_independently() {
        let db = Db::memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let p1 = db.ensure_project(dir.path()).unwrap();
        let p2 = db.ensure_project(other.path()).unwrap();
        let s1 = db.create_session(&p1, "build", "a", None).unwrap();
        let s2 = db.create_session(&p2, "build", "b", None).unwrap();
        db.record_usage(Some(&s1), "fake", "m-a", 10, 1, 0, 0, 1.0, "primary")
            .unwrap();
        db.record_usage(Some(&s1), "fake", "m-a", 30, 3, 0, 0, 3.0, "primary")
            .unwrap();
        db.record_usage(Some(&s2), "fake", "m-b", 20, 2, 0, 0, 2.0, "primary")
            .unwrap();
        db.record_tool_usage(&s1, "bash", 5).unwrap();

        let all = db.usage_totals(None, None, None).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].model, "m-a");
        assert_eq!(all[0].cost, 4.0);
        let by_project = db.usage_totals(None, Some(&p1), None).unwrap();
        assert_eq!(by_project.len(), 1);
        assert_eq!(by_project[0].input, 40);
        let by_model = db.usage_totals(None, None, Some("m-b")).unwrap();
        assert_eq!(by_model.len(), 1);
        assert_eq!(by_model[0].input, 20);
        assert!(
            db.usage_totals(None, Some(&p1), Some("m-b"))
                .unwrap()
                .is_empty()
        );
        assert_eq!(db.tool_usage_totals(None, Some(&p1)).unwrap()[0].calls, 1);
        assert!(db.tool_usage_totals(None, Some(&p2)).unwrap().is_empty());

        let old = freedas_core::paths::now_ms() - 40 * 86_400_000;
        db.lock()
            .execute("UPDATE usage SET created_at = ?1", [old])
            .unwrap();
        assert!(db.usage_totals(Some(30), None, None).unwrap().is_empty());
        assert_eq!(db.usage_totals(Some(60), None, None).unwrap().len(), 2);
    }

    #[test]
    fn the_export_scrubber_keeps_ordinary_values() {
        // A URL or a version is not a secret: the export must keep it.
        let out = scrub_env_assignments("registry=https://registry.npmjs.org/\nversion=1.0\n");
        assert!(
            out.contains("registry=https://registry.npmjs.org/"),
            "{out}"
        );
        assert!(out.contains("version=1.0"), "{out}");
        // A credential is still redacted.
        let out = scrub_env_assignments("API_KEY=sk-proj-abcd1234efgh5678ijkl\n");
        assert!(!out.contains("sk-proj-abcd1234efgh5678ijkl"), "{out}");
        assert!(out.contains("[REDACTED]"), "{out}");
    }

    #[test]
    fn the_recency_term_of_the_memory_ranking_is_live() {
        let db = Db::memory().unwrap();
        db.add_memory("project", None, "fact", "the router picks a model", 0.5)
            .unwrap();
        // The recency term mixed the Julian and the Unix epoch, so it was
        // zero for every row and recency never affected the ranking.
        let v: f64 = db
            .lock()
            .query_row(
                "SELECT MAX(0.0, 1.0 - (strftime('%s', 'now') * 1000.0 - created_at) / 2592000000.0) \
                 FROM memories",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert!(v > 0.0, "the recency term is dead: {v}");
    }

    #[test]
    fn delete_session_does_not_deadlock() {
        let db = Db::memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let sid = db.create_session(&pid, "build", "t", None).unwrap();
        // The delete used to hold the connection mutex and take it again to
        // prune the snapshot repo: the call never returned.
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(db.delete_session(&sid));
        });
        let done = rx.recv_timeout(std::time::Duration::from_secs(5));
        assert!(done.is_ok(), "delete_session hung");
        assert!(done.unwrap().unwrap());
    }

    #[test]
    fn file_backed_db_move_and_delete_use_own_data_dir_for_snapshots() {
        let dir = tempfile::tempdir().unwrap();
        let data_dir = dir.path().join("custom_data");
        let db = Db::open(&data_dir.join("freedas.db")).unwrap();

        let p1_dir = dir.path().join("proj_a");
        let p2_dir = dir.path().join("proj_b");
        std::fs::create_dir_all(&p1_dir).unwrap();
        std::fs::create_dir_all(&p2_dir).unwrap();
        let pid1 = db.ensure_project(&p1_dir).unwrap();
        let pid2 = db.ensure_project(&p2_dir).unwrap();

        let snap1 = data_dir.join("snapshots").join(&pid1);
        std::fs::create_dir_all(snap1.join("repo.git")).unwrap();
        std::fs::write(snap1.join("repo.git/HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(snap1.join("index"), "idx").unwrap();

        let sid = db.create_session(&pid1, "build", "move me", None).unwrap();
        assert!(db.move_session(&sid, &pid2).unwrap());
        let snap2 = data_dir.join("snapshots").join(&pid2);
        assert!(snap2.join("repo.git/HEAD").is_file());
        assert!(snap2.join("index").is_file());

        assert!(db.delete_session(&sid).unwrap());
        assert!(
            !snap2.exists(),
            "empty destination snapshot directory should be pruned on delete"
        );
    }

    #[test]
    fn build_fts_query_formats_alnum_tokens_with_cap() {
        assert_eq!(Db::build_fts_query("  !! "), "");
        assert_eq!(Db::build_fts_query("a bb"), "");
        assert_eq!(
            Db::build_fts_query("pnpm/installs \"cargo\" x1 y"),
            "\"pnpm\" OR \"installs\" OR \"cargo\""
        );
        let many = "one two three four five six seven eight nine ten";
        let q = Db::build_fts_query(many);
        assert_eq!(q.matches(" OR ").count(), 7);
        assert!(!q.contains("nine"));
    }

    #[test]
    fn ensure_project_reuses_existing_rows() {
        let db = Db::memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let first = db.ensure_project(dir.path()).unwrap();
        assert_eq!(first, db.ensure_project(dir.path()).unwrap());
        // Another process already registered this root: its id wins.
        let other = tempfile::tempdir().unwrap();
        let canonical = other
            .path()
            .canonicalize()
            .unwrap()
            .to_string_lossy()
            .to_string();
        db.lock()
            .execute(
                "INSERT INTO projects (id, root, canonical, created_at) VALUES ('prj_other', ?1, ?2, 0)",
                params![other.path().to_string_lossy(), canonical],
            )
            .unwrap();
        assert_eq!("prj_other", db.ensure_project(other.path()).unwrap());
    }

    #[test]
    fn export_import_round_trips_snapshots_and_todos() {
        let db = Db::memory().unwrap();
        let (dir, pid, sid, mid) = seeded(&db);
        db.record_snapshot(&sid, &mid, "abc123").unwrap();
        db.lock()
            .execute(
                "INSERT INTO todos (session_id, id, content, status, priority) VALUES (?1, 't1', 'do it', 'pending', 'high')",
                params![sid],
            )
            .unwrap();
        let root = dir.path();
        let paths = freedas_core::paths::Paths::resolve(root.to_path_buf());
        let text = export_session(&db, &paths, root, Some(&sid), false, "json").unwrap();
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        let report = db.import_session(&pid, &v).unwrap();
        assert_ne!(report.session_id, sid);
        assert_eq!(report.messages, 1);
        let imported = db.list_messages(&report.session_id).unwrap();
        let snapshots = db.list_snapshot_rows(&report.session_id).unwrap();
        assert_eq!(snapshots.len(), 1);
        assert_eq!(snapshots[0].commit_sha, "abc123");
        // The snapshot follows the remapped message id.
        assert_eq!(snapshots[0].message_id, imported[0].id);
        let todos = db.list_todo_rows(&report.session_id).unwrap();
        assert_eq!(todos.len(), 1);
        assert_eq!(todos[0].id, "t1");
        assert_eq!(todos[0].priority, "high");
        assert_eq!(db.list_usage_rows(&report.session_id).unwrap().len(), 1);
    }

    #[test]
    fn recall_memory_fts_respects_scope_and_limit() {
        let db = Db::memory().unwrap();
        db.add_memory(
            "user",
            None,
            "preference",
            "always use pnpm for installs",
            0.9,
        )
        .unwrap();
        let rows = db.recall_memory_fts(None, "pnpm installs", 1).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].0, "preference");
        // A project scope still reaches user-scope records with the ?2/?3 split.
        let rows = db
            .recall_memory_fts(Some("prj_x"), "pnpm installs", 5)
            .unwrap();
        assert_eq!(rows.len(), 1);
    }

    #[test]
    fn newer_schema_version_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("db.sqlite");
        {
            let conn = Connection::open(&path).unwrap();
            conn.pragma_update(None, "user_version", 5).unwrap();
        }
        assert!(Db::open(&path).is_err());
    }

    #[test]
    fn fork_copies_parts_with_timestamps_and_usage() {
        let db = Db::memory().unwrap();
        let (_dir, pid, sid, mid) = seeded(&db);
        let fork = db.fork_session(&pid, &sid, Some(&mid)).unwrap();
        let original_parts = db.list_parts(&sid, &mid).unwrap();
        let copied = db.list_messages(&fork).unwrap();
        assert_eq!(copied.len(), 1);
        let copied_parts = db.list_parts(&fork, &copied[0].id).unwrap();
        assert_eq!(copied_parts[0].created_at, original_parts[0].created_at);
        assert_eq!(db.list_usage_rows(&fork).unwrap().len(), 1);
        // The fork keeps the source id under a new session.
        assert_ne!(copied[0].id, mid);
    }

    #[test]
    fn import_rejects_non_hex_snapshot_sha() {
        let db = Db::memory().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let v = serde_json::json!({
            "version": 1,
            "session": {"id": "ses_src", "title": "t", "agent": "build"},
            "messages": [],
            "usage": [],
            "snapshots": [
                {"id": "snp_1", "messageID": "msg_1", "commitSha": "not a sha!!", "createdAt": 1}
            ],
            "todos": [],
            "permissions": [],
        });
        assert!(db.import_session(&pid, &v).is_err());
        // Nothing is half-imported: the session row rolls back with the tx.
        assert!(db.session_full("ses_src").unwrap().is_none());
        let mut empty_sha = v.clone();
        empty_sha["snapshots"][0]["commitSha"] = serde_json::json!("zzzz");
        assert!(db.import_session(&pid, &empty_sha).is_err());
        let mut ok = v.clone();
        ok["snapshots"][0]["commitSha"] = serde_json::json!("abc123");
        let report = db.import_session(&pid, &ok).unwrap();
        assert_eq!(
            db.list_snapshot_rows(&report.session_id).unwrap()[0].commit_sha,
            "abc123"
        );
    }

    #[test]
    fn prune_snapshots_keeps_newest_n() {
        let db = Db::memory().unwrap();
        let (_dir, _pid, sid, mid) = seeded(&db);
        for i in 0..3 {
            db.record_snapshot(&sid, &format!("{mid}-{i}"), &format!("abc12{i}"))
                .unwrap();
        }
        assert_eq!(db.list_snapshot_rows(&sid).unwrap().len(), 3);
        assert_eq!(db.prune_snapshots(&sid, 2).unwrap(), 1);
        let rows = db.list_snapshot_rows(&sid).unwrap();
        assert_eq!(rows.len(), 2);
        // Ties in `created_at` break by `rowid`: the first capture is gone.
        assert!(!rows.iter().any(|r| r.message_id == format!("{mid}-0")));
        assert_eq!(db.prune_snapshots(&sid, 10).unwrap(), 0);
        assert_eq!(db.prune_snapshots(&sid, 0).unwrap(), 2);
        assert!(db.list_snapshot_rows(&sid).unwrap().is_empty());
    }

    #[test]
    fn v3_to_v4_migration_is_idempotent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("legacy.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(SCHEMA_V1).unwrap();
            conn.execute_batch(SCHEMA_V2).unwrap();
            conn.execute_batch(SCHEMA_V3).unwrap();
            conn.pragma_update(None, "user_version", 3).unwrap();
            conn.execute(
                "INSERT INTO projects (id, root, canonical, created_at) VALUES ('prj_1', '/tmp/p', '/tmp/p', 1)",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO sessions (id, project_id, title, agent, status, created_at, updated_at) VALUES ('ses_old', 'prj_1', 'legacy', 'build', 'idle', 1, 1)",
                [],
            )
            .unwrap();
        }
        let db = Db::open(&path).unwrap();
        let ver: i64 = db
            .lock()
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(ver, 4);
        let ses = db.get_session_any_project("ses_old").unwrap().unwrap();
        assert_eq!(ses.cwd, "/tmp/p");
        assert!(ses.interactive);
        drop(db);
        // Re-opening is a no-op and preserves existing data.
        let db2 = Db::open(&path).unwrap();
        assert!(db2.get_session_any_project("ses_old").unwrap().is_some());
    }

    #[test]
    fn prompt_history_record_list_and_search() {
        let db = Db::memory().unwrap();
        let d1 = tempfile::tempdir().unwrap();
        let d2 = tempfile::tempdir().unwrap();
        let p1 = db.ensure_project(d1.path()).unwrap();
        let p2 = db.ensure_project(d2.path()).unwrap();
        let cwd1 = d1.path().to_string_lossy().to_string();
        let cwd2 = d2.path().to_string_lossy().to_string();

        // Blank prompts are ignored.
        assert_eq!(
            db.record_prompt_history(Some(&p1), &cwd1, "   \n").unwrap(),
            0
        );

        let id1 = db
            .record_prompt_history(Some(&p1), &cwd1, "fix parser bug")
            .unwrap();
        // Consecutive duplicate in same cwd bumps timestamp rather than adding a row.
        let id1_dup = db
            .record_prompt_history(Some(&p1), &cwd1, "fix parser bug")
            .unwrap();
        assert_eq!(id1, id1_dup);

        let id2 = db
            .record_prompt_history(Some(&p1), &cwd1, "add 100% test coverage")
            .unwrap();
        assert_ne!(id1, id2);
        let _id3 = db
            .record_prompt_history(Some(&p2), &cwd2, "Refactor Auth Flow")
            .unwrap();

        let all = db.list_prompt_history(10, None).unwrap();
        assert_eq!(all.len(), 3);
        assert_eq!(all[0].prompt_text, "Refactor Auth Flow");

        let by_pid = db.list_prompt_history(10, Some(&p1)).unwrap();
        assert_eq!(by_pid.len(), 2);
        let by_cwd = db.list_prompt_history(10, Some(&cwd2)).unwrap();
        assert_eq!(by_cwd.len(), 1);
        assert_eq!(by_cwd[0].prompt_text, "Refactor Auth Flow");

        let hits = db.search_prompt_history("auth", 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].prompt_text, "Refactor Auth Flow");
        // `%` must be matched literally, not as a SQL wildcard.
        let pct_hits = db.search_prompt_history("100%", 10).unwrap();
        assert_eq!(pct_hits.len(), 1);
        assert_eq!(pct_hits[0].prompt_text, "add 100% test coverage");
    }

    #[test]
    fn session_management_query_archive_rename_delete_and_cross_project() {
        let db = Db::memory().unwrap();
        let d1 = tempfile::tempdir().unwrap();
        let d2 = tempfile::tempdir().unwrap();
        let sub1 = d1.path().join("packages/app");
        std::fs::create_dir_all(&sub1).unwrap();
        let p1 = db.ensure_project(d1.path()).unwrap();
        let p2 = db.ensure_project(d2.path()).unwrap();
        let sub1_str = sub1.to_string_lossy().to_string();
        let d2_str = d2.path().to_string_lossy().to_string();

        let s1 = db
            .create_session_with(&p1, "build", "Fix login", None, Some(&sub1_str), true)
            .unwrap();
        db.set_session_model(&s1, "openai", "gpt-5", None).unwrap();
        let m1 = db.add_message(&s1, "user", &serde_json::json!({})).unwrap();
        db.add_part(
            &s1,
            &m1,
            0,
            "text",
            &serde_json::json!({"text": "Please fix OAuth callback"}),
        )
        .unwrap();
        let m2 = db
            .add_message(&s1, "assistant", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &s1,
            &m2,
            0,
            "text",
            &serde_json::json!({"text": "Updated redirect URI check"}),
        )
        .unwrap();

        let s_headless = db
            .create_session_with(&p1, "build", "Batch job", None, Some(&sub1_str), false)
            .unwrap();
        let s_sub = db.create_session(&p1, "explore", "Subagent", None).unwrap();
        db.set_session_parent(&s_sub, &s1).unwrap();

        let s2 = db
            .create_session_with(&p2, "plan", "Other repo", None, Some(&d2_str), true)
            .unwrap();

        // Updated timestamps for deterministic ordering (s2 newest, then s1).
        db.lock()
            .execute(
                "UPDATE sessions SET updated_at = 100 WHERE id = ?1",
                params![s1],
            )
            .unwrap();
        db.lock()
            .execute(
                "UPDATE sessions SET updated_at = 200 WHERE id = ?1",
                params![s2],
            )
            .unwrap();

        // Scope Cwd excludes s2, and non-interactive/subagents are excluded by default.
        let cwd_rows = db
            .query_sessions(&SessionListFilter {
                scope: SessionScope::Cwd(sub1_str.clone()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(cwd_rows.len(), 1);
        assert_eq!(cwd_rows[0].id, s1);
        assert_eq!(cwd_rows[0].cwd, sub1_str);
        assert_eq!(cwd_rows[0].model.as_deref(), Some("openai/gpt-5"));
        assert_eq!(cwd_rows[0].message_count, 2);
        assert_eq!(
            cwd_rows[0].last_user_preview.as_deref(),
            Some("Please fix OAuth callback")
        );
        assert_eq!(
            cwd_rows[0].last_assistant_preview.as_deref(),
            Some("Updated redirect URI check")
        );

        // include_non_interactive surfaces headless + subagent sessions.
        let with_ni = db
            .query_sessions(&SessionListFilter {
                scope: SessionScope::Project(p1.clone()),
                include_non_interactive: true,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(with_ni.len(), 3);
        assert!(with_ni.iter().any(|r| r.id == s_headless && !r.interactive));

        // Search matches message text as well as title.
        let search_hits = db
            .query_sessions(&SessionListFilter {
                scope: SessionScope::All,
                search: Some("OAuth callback".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(search_hits.len(), 1);
        assert_eq!(search_hits[0].id, s1);

        // Pagination (limit/offset) across All scope.
        let page1 = db
            .query_sessions(&SessionListFilter {
                scope: SessionScope::All,
                limit: 1,
                offset: 0,
                ..Default::default()
            })
            .unwrap();
        let page2 = db
            .query_sessions(&SessionListFilter {
                scope: SessionScope::All,
                limit: 1,
                offset: 1,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(page1[0].id, s2);
        assert_eq!(page2[0].id, s1);

        // Archive / unarchive / rename / cross-project lookup / delete.
        assert!(db.archive_session(&s1).unwrap());
        let active_p1 = db
            .query_sessions(&SessionListFilter {
                scope: SessionScope::Project(p1.clone()),
                ..Default::default()
            })
            .unwrap();
        assert!(active_p1.is_empty());
        let archived_p1 = db
            .query_sessions(&SessionListFilter {
                scope: SessionScope::Project(p1.clone()),
                only_archived: true,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(archived_p1.len(), 1);
        assert!(archived_p1[0].archived);

        // Cross-project lookup works even while archived.
        let cross = db.get_session_any_project(&s1).unwrap().unwrap();
        assert_eq!(cross.project_id, p1);
        assert_eq!(cross.cwd, sub1_str);
        assert!(cross.archived);

        assert!(db.unarchive_session(&s1).unwrap());
        assert!(db.try_rename_session(&s1, "Renamed login").unwrap());
        assert_eq!(
            db.get_session_any_project(&s1).unwrap().unwrap().title,
            "Renamed login"
        );

        db.push_redo(&s1, &m2, "abc123", &DeletedSet::default())
            .unwrap();
        assert!(db.delete_session(&s1).unwrap());
        assert!(db.get_session_any_project(&s1).unwrap().is_none());
        let redo_left: i64 = db
            .lock()
            .query_row(
                "SELECT COUNT(*) FROM redo_stack WHERE session_id = ?1",
                params![s1],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(redo_left, 0);
    }

    #[test]
    fn fresh_db_creates_v4_sessions_and_defers_prompt_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("fresh.db");
        let db = Db::open(&path).unwrap();
        let ver: i64 = db
            .lock()
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(ver, 4);

        {
            let conn = db.lock();
            assert!(table_has_column(&conn, "sessions", "archived").unwrap());
            assert!(table_has_column(&conn, "sessions", "cwd").unwrap());
            assert!(table_has_column(&conn, "sessions", "interactive").unwrap());
            let has_prompt_history: bool = conn
                .query_row(
                    "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'prompt_history'",
                    [],
                    |_| Ok(true),
                )
                .optional()
                .unwrap()
                .unwrap_or(false);
            assert!(
                !has_prompt_history,
                "prompt_history must be deferred lazily off Db::open"
            );
            let has_memories_fts: bool = conn
                .query_row(
                    "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'memories_fts'",
                    [],
                    |_| Ok(true),
                )
                .optional()
                .unwrap()
                .unwrap_or(false);
            assert!(
                !has_memories_fts,
                "memories_fts must be deferred lazily off Db::open"
            );
        }

        // First prompt-history read initializes the table cleanly and returns empty.
        assert!(db.list_prompt_history(10, None).unwrap().is_empty());
        assert!(db.search_prompt_history("hello", 10).unwrap().is_empty());
        assert!(
            db.search_prompt_history_in("hello", 10, Some("/tmp"))
                .unwrap()
                .is_empty()
        );
        let id = db
            .record_prompt_history(None, "/tmp", "hello world")
            .unwrap();
        assert!(id > 0);
        drop(db);

        // Re-opening works with both fast-path open and lazy prompt-history access.
        let db2 = Db::open(&path).unwrap();
        let rows = db2.search_prompt_history("hello", 10).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].prompt_text, "hello world");

        // First memory write/query lazily creates memories_fts and triggers.
        db2.add_memory("user", None, "fact", "lazy fts5 memory", 0.9)
            .unwrap();
        let mem_rows = db2.recall_memory_fts(None, "fts5 memory", 5).unwrap();
        assert_eq!(mem_rows.len(), 1);
        assert_eq!(mem_rows[0].1, "lazy fts5 memory");

        // Existing DB with pre-existing memory rows but no FTS index rebuilds on first query.
        let legacy_path = dir.path().join("legacy-no-fts.db");
        {
            let conn = Connection::open(&legacy_path).unwrap();
            conn.execute_batch(BASE_SCHEMA).unwrap();
            conn.pragma_update(None, "user_version", 4).unwrap();
            conn.execute(
                "INSERT INTO memories (id, scope, kind, text, confidence, created_at) VALUES ('mem_old', 'user', 'fact', 'preexisting row', 0.9, 1)",
                [],
            )
            .unwrap();
        }
        let legacy_db = Db::open(&legacy_path).unwrap();
        let legacy_hits = legacy_db.recall_memory_fts(None, "preexisting", 5).unwrap();
        assert_eq!(legacy_hits.len(), 1);
        assert_eq!(legacy_hits[0].1, "preexisting row");
    }

    #[test]
    fn recall_memory_fts_does_not_create_fts_tables_until_memory_inserted() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lazy-fts-empty.db");
        let db = Db::open(&path).unwrap();

        assert!(
            db.recall_memory_fts(None, "graphql schema", 5)
                .unwrap()
                .is_empty()
        );
        assert!(
            db.recall_memory_fts_with(Some("prj_1"), "rust", 5, false)
                .unwrap()
                .is_empty()
        );
        assert!(!db.delete_memory("mem_missing").unwrap());

        assert_eq!(
            db.memories_fts_object_count().unwrap(),
            0,
            "memories_fts, triggers, and shadow tables must not be created while memories is empty"
        );

        db.add_memory("user", None, "fact", "prefers cargo nextest", 0.9)
            .unwrap();
        assert!(
            db.memories_fts_object_count().unwrap() >= 4,
            "inserting a memory must initialize memories_fts and its triggers"
        );
        let hits = db.recall_memory_fts(None, "nextest", 5).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].1, "prefers cargo nextest");
    }

    #[test]
    fn session_git_branch_and_cross_db_fork_work() {
        let src = Db::memory().unwrap();
        let pid = src.ensure_project(Path::new("/tmp/proj-a")).unwrap();
        let sid = src.create_session(&pid, "build", "work", None).unwrap();
        let um = src
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        src.add_part(&sid, &um, 0, "text", &serde_json::json!({"text": "hello"}))
            .unwrap();
        assert!(src.set_session_git_branch(&sid, "feat/wave9").unwrap());

        let summary = src.get_session_any_project(&sid).unwrap().unwrap();
        assert_eq!(summary.git_branch.as_deref(), Some("feat/wave9"));

        let dst = Db::memory().unwrap();
        let dst_pid = dst.ensure_project(Path::new("/tmp/proj-b")).unwrap();
        let forked = src.fork_session_to(&dst, &dst_pid, &sid, None).unwrap();
        let f_summary = dst.get_session_any_project(&forked).unwrap().unwrap();
        assert_eq!(f_summary.git_branch.as_deref(), Some("feat/wave9"));
        assert_eq!(dst.list_messages(&forked).unwrap().len(), 1);
        dst.shrink_memory();
    }

    #[test]
    fn wal_uses_synchronous_normal_and_list_parts_for_session_batches_ordered() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("wal-batch.db");
        let db = Db::open(&db_path).unwrap();
        {
            let conn = db.lock();
            let journal: String = conn
                .query_row("PRAGMA journal_mode", [], |r| r.get(0))
                .unwrap();
            let sync_mode: i64 = conn
                .query_row("PRAGMA synchronous", [], |r| r.get(0))
                .unwrap();
            assert_eq!(journal.to_ascii_lowercase(), "wal");
            // SQLite PRAGMA synchronous: 1 == NORMAL.
            assert_eq!(sync_mode, 1);
        }

        let pid = db.ensure_project(dir.path()).unwrap();
        let s1 = db.create_session(&pid, "build", "s1", None).unwrap();
        let s2 = db.create_session(&pid, "build", "s2", None).unwrap();
        let m1 = db.add_message(&s1, "user", &serde_json::json!({})).unwrap();
        let m2 = db
            .add_message(&s1, "assistant", &serde_json::json!({}))
            .unwrap();
        let m_other = db.add_message(&s2, "user", &serde_json::json!({})).unwrap();

        // Insert out of idx order to verify grouping and per-message idx sorting.
        db.add_part(&s1, &m1, 2, "text", &serde_json::json!({"text": "two"}))
            .unwrap();
        db.add_part(&s1, &m1, 0, "text", &serde_json::json!({"text": "zero"}))
            .unwrap();
        db.add_part(&s1, &m1, 1, "text", &serde_json::json!({"text": "one"}))
            .unwrap();
        db.add_part(&s1, &m2, 0, "text", &serde_json::json!({"text": "reply"}))
            .unwrap();
        db.add_part(
            &s2,
            &m_other,
            0,
            "text",
            &serde_json::json!({"text": "other-session"}),
        )
        .unwrap();

        let grouped = db.list_parts_for_session(&s1).unwrap();
        assert_eq!(grouped.len(), 2);
        assert!(!grouped.contains_key(&m_other));

        let m1_parts = &grouped[&m1];
        let idxs: Vec<i64> = m1_parts.iter().map(|p| p.idx).collect();
        assert_eq!(idxs, vec![0, 1, 2]);
        assert!(m1_parts[0].data.contains("zero"));
        assert!(m1_parts[2].data.contains("two"));
        assert_eq!(grouped[&m2].len(), 1);
        assert!(grouped[&m2][0].data.contains("reply"));

        let subset = db
            .list_parts_for_message_ids(&s1, &[m2.as_str(), m2.as_str(), m_other.as_str()])
            .unwrap();
        assert_eq!(subset.len(), 1);
        assert!(subset[&m2][0].data.contains("reply"));
        assert!(db.list_parts_for_message_ids(&s1, &[]).unwrap().is_empty());
    }

    #[test]
    fn list_parts_for_session_uses_composite_index_without_temp_sort_and_backfills_v4() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v4-legacy.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(BASE_SCHEMA).unwrap();
            conn.execute("DROP INDEX idx_parts_session_msg", [])
                .unwrap();
            conn.pragma_update(None, "user_version", 4).unwrap();
        }
        let db = Db::open(&path).unwrap();
        let conn = db.lock();
        let mut stmt = conn
            .prepare(
                "EXPLAIN QUERY PLAN SELECT message_id, id, idx, kind, data, created_at \
                 FROM parts WHERE session_id = ?1 ORDER BY message_id, idx",
            )
            .unwrap();
        let details: Vec<String> = stmt
            .query_map(params!["ses_1"], |r| r.get::<_, String>(3))
            .unwrap()
            .collect::<std::result::Result<Vec<_>, _>>()
            .unwrap();
        let joined = details.join(" | ");
        assert!(
            joined.contains("idx_parts_session_msg"),
            "expected idx_parts_session_msg in query plan: {joined}"
        );
        assert!(
            !joined.contains("TEMP B-TREE"),
            "expected no temp sort in query plan: {joined}"
        );
    }

    #[test]
    fn fork_session_and_fork_session_to_remap_compaction_keep_from_message_id() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let sid = db.create_session(&pid, "build", "src", None).unwrap();

        let u0 = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        let a0 = db
            .add_message(&sid, "assistant", &serde_json::json!({}))
            .unwrap();
        let u1 = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &u1,
            0,
            "text",
            &serde_json::json!({"text": "kept tail"}),
        )
        .unwrap();
        let comp = db
            .add_message(
                &sid,
                "system",
                &serde_json::json!({"compaction": true, "keep_from_message_id": u1}),
            )
            .unwrap();
        db.add_part(
            &sid,
            &comp,
            0,
            "compaction",
            &serde_json::json!({"summary": "sum"}),
        )
        .unwrap();
        assert_ne!(u0, a0);

        // Same-DB fork_session remaps keep_from_message_id to the forked u1 id.
        let forked_id = db.fork_session(&pid, &sid, None).unwrap();
        let forked_msgs = db.list_messages(&forked_id).unwrap();
        assert_eq!(forked_msgs.len(), 4);
        let forked_u1 = &forked_msgs[2].id;
        assert_ne!(forked_u1, &u1);
        let forked_comp_meta: serde_json::Value =
            serde_json::from_str(&forked_msgs[3].metadata).unwrap();
        assert_eq!(forked_comp_meta["keep_from_message_id"], *forked_u1);
        assert_eq!(forked_msgs[0].metadata, "{}");

        // Cross-DB fork_session_to (used by --ephemeral -S) also remaps keep_from_message_id.
        let dest = Db::memory().unwrap();
        let dest_pid = dest.ensure_project(dir.path()).unwrap();
        let eph_id = db.fork_session_to(&dest, &dest_pid, &sid, None).unwrap();
        let eph_msgs = dest.list_messages(&eph_id).unwrap();
        assert_eq!(eph_msgs.len(), 4);
        let eph_u1 = &eph_msgs[2].id;
        assert_ne!(eph_u1, &u1);
        let eph_comp_meta: serde_json::Value = serde_json::from_str(&eph_msgs[3].metadata).unwrap();
        assert_eq!(eph_comp_meta["keep_from_message_id"], *eph_u1);
    }

    #[test]
    fn import_session_remaps_compaction_keep_from_message_id_on_collision() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let sid = db.create_session(&pid, "build", "src", None).unwrap();

        let u0 = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(&sid, &u0, 0, "text", &serde_json::json!({"text": "old"}))
            .unwrap();
        let u1 = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(&sid, &u1, 0, "text", &serde_json::json!({"text": "kept"}))
            .unwrap();
        let comp = db
            .add_message(
                &sid,
                "system",
                &serde_json::json!({"compaction": true, "keep_from_message_id": u1}),
            )
            .unwrap();
        db.add_part(
            &sid,
            &comp,
            0,
            "compaction",
            &serde_json::json!({"summary": "sum"}),
        )
        .unwrap();

        let paths = freedas_core::paths::Paths::resolve(dir.path().to_path_buf());
        let exported: serde_json::Value = serde_json::from_str(
            &export_session(&db, &paths, dir.path(), Some(&sid), false, "json").unwrap(),
        )
        .unwrap();

        // Importing back into the same DB causes message ID collisions -> IDs remap.
        let report = db.import_session(&pid, &exported).unwrap();
        assert_ne!(report.session_id, sid);
        assert!(report.remapped > 0);
        let imported_msgs = db.list_messages(&report.session_id).unwrap();
        assert_eq!(imported_msgs.len(), 3);
        let new_u1 = &imported_msgs[1].id;
        assert_ne!(new_u1, &u1);
        let meta: serde_json::Value = serde_json::from_str(&imported_msgs[2].metadata).unwrap();
        assert_eq!(meta["keep_from_message_id"], *new_u1);
    }

    #[test]
    fn query_sessions_batched_enrichment_matches_single_session_summary() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();

        // 1. Empty session, no model
        let s_empty = db.create_session(&pid, "build", "empty", None).unwrap();

        // 2. User-only session with long text > 160 chars
        let s_user = db.create_session(&pid, "build", "user-only", None).unwrap();
        let long_txt = "word ".repeat(50);
        let um = db
            .add_message(&s_user, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &s_user,
            &um,
            0,
            "text",
            &serde_json::json!({"text": long_txt}),
        )
        .unwrap();
        db.set_session_model(&s_user, "openai", "gpt-4o", None)
            .unwrap();

        // 3. Both user and assistant with fallback JSON model on assistant message
        let s_both = db.create_session(&pid, "plan", "both", None).unwrap();
        let u1 = db
            .add_message(&s_both, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &s_both,
            &u1,
            0,
            "text",
            &serde_json::json!({"text": "first prompt"}),
        )
        .unwrap();
        let a1 = db
            .add_message(&s_both, "assistant", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &s_both,
            &a1,
            0,
            "text",
            &serde_json::json!({"text": "assistant reply"}),
        )
        .unwrap();
        db.set_message_model(
            &s_both,
            &a1,
            &serde_json::json!({"provider": "anthropic", "id": "claude-sonnet-4-5"}),
        )
        .unwrap();

        let listed = db
            .query_sessions(&SessionListFilter {
                scope: SessionScope::Project(pid),
                limit: 20,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(listed.len(), 3);
        for batch_summary in &listed {
            let single = db
                .get_session_any_project(&batch_summary.id)
                .unwrap()
                .expect("single session lookup");
            assert_eq!(batch_summary.message_count, single.message_count);
            assert_eq!(batch_summary.last_user_preview, single.last_user_preview);
            assert_eq!(
                batch_summary.last_assistant_preview,
                single.last_assistant_preview
            );
            assert_eq!(batch_summary.preview, single.preview);
            assert_eq!(batch_summary.model, single.model);
        }
        let s_both_sum = listed.iter().find(|s| s.id == s_both).unwrap();
        assert_eq!(
            s_both_sum.model.as_deref(),
            Some("anthropic/claude-sonnet-4-5")
        );
        assert_eq!(s_both_sum.message_count, 2);
        let s_empty_sum = listed.iter().find(|s| s.id == s_empty).unwrap();
        assert_eq!(s_empty_sum.message_count, 0);
        assert!(s_empty_sum.preview.is_none());
        let s_user_sum = listed.iter().find(|s| s.id == s_user).unwrap();
        assert_eq!(s_user_sum.model.as_deref(), Some("openai/gpt-4o"));
        assert!(
            s_user_sum
                .last_user_preview
                .as_deref()
                .is_some_and(|p| p.ends_with('…'))
        );
    }

    #[test]
    fn query_sessions_ordered_created_desc_paginates_without_full_fetch() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();

        let mut ids = Vec::new();
        for i in 0..5 {
            std::thread::sleep(std::time::Duration::from_millis(8));
            ids.push(
                db.create_session(&pid, "build", &format!("Created {i}"), None)
                    .unwrap(),
            );
        }
        // Make oldest session newest by updated_at; CreatedDesc must keep creation order.
        std::thread::sleep(std::time::Duration::from_millis(8));
        db.rename_session(&ids[0], "Created 0 touched").unwrap();

        let page0 = db
            .query_sessions_ordered(
                &SessionListFilter {
                    scope: SessionScope::Project(pid.clone()),
                    limit: 2,
                    offset: 0,
                    ..Default::default()
                },
                SessionOrder::CreatedDesc,
            )
            .unwrap();
        let page1 = db
            .query_sessions_ordered(
                &SessionListFilter {
                    scope: SessionScope::Project(pid.clone()),
                    limit: 2,
                    offset: 2,
                    ..Default::default()
                },
                SessionOrder::CreatedDesc,
            )
            .unwrap();
        let page2 = db
            .query_sessions_ordered(
                &SessionListFilter {
                    scope: SessionScope::Project(pid.clone()),
                    limit: 2,
                    offset: 4,
                    ..Default::default()
                },
                SessionOrder::CreatedDesc,
            )
            .unwrap();
        assert_eq!(
            page0.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            vec![ids[4].as_str(), ids[3].as_str()]
        );
        assert_eq!(
            page1.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            vec![ids[2].as_str(), ids[1].as_str()]
        );
        assert_eq!(
            page2.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            vec![ids[0].as_str()]
        );

        let updated_top = db
            .query_sessions_ordered(
                &SessionListFilter {
                    scope: SessionScope::Project(pid),
                    limit: 1,
                    offset: 0,
                    ..Default::default()
                },
                SessionOrder::UpdatedDesc,
            )
            .unwrap();
        assert_eq!(updated_top[0].id, ids[0]);
    }

    #[test]
    fn session_usage_totals_isolates_per_session_tokens_and_cost() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let s1 = db.create_session(&pid, "build", "s1", None).unwrap();
        let s2 = db.create_session(&pid, "build", "s2", None).unwrap();
        assert_eq!(db.session_usage_totals(&s1).unwrap(), (0, 0, 0.0));
        db.record_usage(Some(&s1), "openai", "gpt-4o", 1200, 300, 0, 0, 0.02, "chat")
            .unwrap();
        assert_eq!(db.session_usage_totals(&s1).unwrap(), (1200, 300, 0.02));
        assert_eq!(db.session_usage_totals(&s2).unwrap(), (0, 0, 0.0));
    }

    #[test]
    fn memory_hash_and_scrub_preserve_normalized_semantics() {
        assert_eq!(
            Db::memory_hash("  Hello   WORLD "),
            Db::memory_hash("hello world")
        );
        assert_eq!(Db::memory_hash("  CAFÉ   bar"), Db::memory_hash("café bar"));
        assert_eq!(
            scrub_text(
                "/Users/alice/proj\nAPI_KEY=plain_val\nok=true\n",
                "/Users/alice"
            ),
            "~/proj\nAPI_KEY=[REDACTED]\nok=true\n"
        );
        assert_eq!(
            scrub_env_assignments("registry=https://example.com\n"),
            "registry=https://example.com\n"
        );
    }

    #[test]
    fn export_markdown_sanitizes_parts_and_preserves_usage() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let sid = db.create_session(&pid, "build", "md-test", None).unwrap();
        let mid = db
            .add_message(&sid, "assistant", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &mid,
            0,
            "text",
            &serde_json::json!({"text": "/Users/alice/repo\nAPI_KEY=secret123"}),
        )
        .unwrap();
        db.add_part(
            &sid,
            &mid,
            1,
            "tool",
            &serde_json::json!({"name": "bash", "cmd": "ls"}),
        )
        .unwrap();
        db.add_part(
            &sid,
            &mid,
            2,
            "compaction",
            &serde_json::json!({"summary": "kept key facts"}),
        )
        .unwrap();
        db.record_usage(Some(&sid), "openai", "gpt-5", 10, 5, 0, 0, 0.001, "chat")
            .unwrap();

        let mut paths = freedas_core::paths::Paths::resolve(dir.path().to_path_buf());
        paths.home = std::path::PathBuf::from("/Users/alice");
        let md = export_session(&db, &paths, dir.path(), Some(&sid), true, "markdown").unwrap();
        assert!(md.contains("# md-test"), "{md}");
        assert!(md.contains("~/repo"), "{md}");
        assert!(md.contains("API_KEY=[REDACTED]"), "{md}");
        assert!(!md.contains("secret123"), "{md}");
        assert!(md.contains("```json\n"), "{md}");
        assert!(md.contains("> compaction: kept key facts"), "{md}");
        assert!(md.contains("## Usage"), "{md}");
        assert!(md.contains("- openai / gpt-5: in 10 out 5"), "{md}");

        let json_out = export_session(&db, &paths, dir.path(), Some(&sid), true, "json").unwrap();
        assert!(json_out.contains("~/repo"), "{json_out}");
        assert!(json_out.contains("API_KEY=[REDACTED]"), "{json_out}");
        assert!(!json_out.contains("secret123"), "{json_out}");
    }

    #[test]
    fn session_antigravity_id_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let db = Db::memory().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let sid = db.create_session(&pid, "build", "agy", None).unwrap();
        assert_eq!(db.session_antigravity_id(&sid).unwrap(), None);
        assert!(!db.set_session_antigravity_id(&sid, "   ").unwrap());
        assert!(db.set_session_antigravity_id(&sid, "agy-sid-123").unwrap());
        assert_eq!(
            db.session_antigravity_id(&sid).unwrap().as_deref(),
            Some("agy-sid-123")
        );
    }

    fn insert_usage_at(
        db: &Db,
        session_id: Option<&str>,
        provider: &str,
        metrics: (i64, i64, i64, f64),
        created_at: i64,
    ) {
        let (input, output, cache_read, cost) = metrics;
        let id = format!("u_{}", ulid::Ulid::generate());
        db.lock()
            .execute(
                "INSERT INTO usage (id, session_id, provider, model, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, cost_usd, kind, created_at) \
                 VALUES (?1, ?2, ?3, 'test-model', ?4, ?5, ?6, 0, ?7, 'chat', ?8)",
                params![id, session_id, provider, input, output, cache_read, cost, created_at],
            )
            .unwrap();
    }

    #[test]
    fn usage_window_empty_and_rolling_5h_expiry_and_resets_in() {
        let db = Db::memory().unwrap();
        let now = 1_000_000_000i64;

        let empty = db.usage_window_at(now, WINDOW_5H_MS, None, None).unwrap();
        assert_eq!(
            empty,
            UsageWindowSummary {
                window_ms: WINDOW_5H_MS,
                provider: None,
                turns: 0,
                input: 0,
                output: 0,
                cache_read: 0,
                cost: 0.0,
                oldest_at_ms: None,
            }
        );
        assert_eq!(empty.tokens(), 0);
        assert_eq!(empty.resets_in_ms(now), None);
        assert!(
            db.usage_window_providers_at(now, WINDOW_5H_MS, None)
                .unwrap()
                .is_empty()
        );

        let dir = tempfile::tempdir().unwrap();
        let pid = db.ensure_project(dir.path()).unwrap();
        let sid = db.create_session(&pid, "build", "quota-5h", None).unwrap();

        // Excluded: 1ms older than the 5h cutoff.
        insert_usage_at(
            &db,
            Some(&sid),
            "openai",
            (999, 111, 50, 9.0),
            now - WINDOW_5H_MS - 1,
        );
        // Included: 1ms inside the 5h cutoff.
        let oldest_in_5h = now - WINDOW_5H_MS + 1;
        insert_usage_at(&db, Some(&sid), "openai", (100, 40, 10, 0.25), oldest_in_5h);
        // Included: at now.
        insert_usage_at(&db, Some(&sid), "openai", (200, 60, 20, 0.75), now);
        // Excluded: future timestamp beyond now_ms.
        insert_usage_at(&db, Some(&sid), "openai", (500, 500, 0, 5.0), now + 1);

        let summary = db
            .usage_window_at(now, WINDOW_5H_MS, Some("openai"), Some(&pid))
            .unwrap();
        assert_eq!(summary.window_ms, WINDOW_5H_MS);
        assert_eq!(summary.provider.as_deref(), Some("openai"));
        assert_eq!(summary.turns, 2);
        assert_eq!(summary.input, 300);
        assert_eq!(summary.output, 100);
        assert_eq!(summary.tokens(), 400);
        assert_eq!(summary.cache_read, 30);
        assert!((summary.cost - 1.0).abs() < 1e-12);
        assert_eq!(summary.oldest_at_ms, Some(oldest_in_5h));
        assert_eq!(summary.resets_in_ms(now), Some(1));

        // Exact boundary `now - WINDOW_5H_MS` is included (`created_at >= cutoff`).
        insert_usage_at(
            &db,
            Some(&sid),
            "openai",
            (50, 25, 5, 0.1),
            now - WINDOW_5H_MS,
        );
        let at_cutoff = db
            .usage_window_at(now, WINDOW_5H_MS, Some("openai"), None)
            .unwrap();
        assert_eq!(at_cutoff.turns, 3);
        assert_eq!(at_cutoff.tokens(), 475);
        assert_eq!(at_cutoff.oldest_at_ms, Some(now - WINDOW_5H_MS));
        assert_eq!(at_cutoff.resets_in_ms(now), Some(0));

        // Direct resets_in_ms guard: turns == 0 returns None even if oldest_at_ms is set,
        // and past expiry clamps to 0.
        let zero_turns = UsageWindowSummary {
            window_ms: WINDOW_5H_MS,
            turns: 0,
            oldest_at_ms: Some(now),
            ..Default::default()
        };
        assert_eq!(zero_turns.resets_in_ms(now), None);
        let past_expiry = UsageWindowSummary {
            window_ms: WINDOW_5H_MS,
            turns: 1,
            oldest_at_ms: Some(now - WINDOW_5H_MS - 500),
            ..Default::default()
        };
        assert_eq!(past_expiry.resets_in_ms(now), Some(0));
    }

    #[test]
    fn usage_window_7d_providers_and_project_filter_and_index_backfill() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v4-usage-index.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(BASE_SCHEMA).unwrap();
            conn.execute("DROP INDEX usage_created_at", []).unwrap();
            conn.execute("DROP INDEX usage_provider_created", [])
                .unwrap();
            conn.pragma_update(None, "user_version", 4).unwrap();
        }
        let db = Db::open(&path).unwrap();
        {
            let conn = db.lock();
            let ver: i64 = conn
                .query_row("PRAGMA user_version", [], |r| r.get(0))
                .unwrap();
            assert_eq!(ver, 4);

            let plan_all_sql = format!(
                "EXPLAIN QUERY PLAN {}",
                Db::build_usage_window_sql(false, false, false)
            );
            let plan_all = conn
                .prepare(&plan_all_sql)
                .unwrap()
                .query_map(params![0i64, 1_000_000i64], |r| r.get::<_, String>(3))
                .unwrap()
                .collect::<std::result::Result<Vec<_>, _>>()
                .unwrap()
                .join(" | ");
            assert!(
                plan_all.contains("usage_created_at"),
                "expected usage_created_at in query plan: {plan_all}"
            );

            let plan_prov_sql = format!(
                "EXPLAIN QUERY PLAN {}",
                Db::build_usage_window_sql(false, true, false)
            );
            let plan_prov = conn
                .prepare(&plan_prov_sql)
                .unwrap()
                .query_map(params![0i64, 1_000_000i64, "openai"], |r| {
                    r.get::<_, String>(3)
                })
                .unwrap()
                .collect::<std::result::Result<Vec<_>, _>>()
                .unwrap()
                .join(" | ");
            assert!(
                plan_prov.contains("usage_provider_created"),
                "expected usage_provider_created in query plan: {plan_prov}"
            );
        }

        let p1_dir = tempfile::tempdir().unwrap();
        let p2_dir = tempfile::tempdir().unwrap();
        let p1 = db.ensure_project(p1_dir.path()).unwrap();
        let p2 = db.ensure_project(p2_dir.path()).unwrap();
        let s1 = db.create_session(&p1, "build", "s1", None).unwrap();
        let s2 = db.create_session(&p2, "build", "s2", None).unwrap();

        let now = 2_000_000_000i64;
        // Outside 7d window: excluded.
        insert_usage_at(
            &db,
            Some(&s1),
            "anthropic",
            (5_000, 1_000, 0, 5.0),
            now - WINDOW_7D_MS - 10,
        );
        // Inside 7d: anthropic has 300 tokens across 2 turns in p1.
        insert_usage_at(
            &db,
            Some(&s1),
            "anthropic",
            (100, 50, 12, 0.4),
            now - 3 * 86_400_000,
        );
        insert_usage_at(&db, Some(&s1), "anthropic", (100, 50, 8, 0.6), now - 1_000);
        // Inside 7d: openai has 300 tokens across 1 turn in p1 (ties tokens, fewer turns).
        insert_usage_at(&db, Some(&s1), "openai", (220, 80, 0, 0.9), now - 5_000);
        // Inside 7d: gemini has 900 tokens in p2.
        insert_usage_at(&db, Some(&s2), "gemini", (600, 300, 40, 1.2), now - 2_000);
        // Inside 7d: session-less usage row (included when project_id is None).
        insert_usage_at(&db, None, "anthropic", (70, 30, 0, 0.1), now - 500);

        let all_7d = db.usage_window_at(now, WINDOW_7D_MS, None, None).unwrap();
        assert_eq!(all_7d.turns, 5);
        assert_eq!(all_7d.input, 1_090);
        assert_eq!(all_7d.output, 510);
        assert_eq!(all_7d.tokens(), 1_600);
        assert_eq!(all_7d.cache_read, 60);
        assert!((all_7d.cost - 3.2).abs() < 1e-12);
        assert_eq!(all_7d.oldest_at_ms, Some(now - 3 * 86_400_000));

        let providers_all = db
            .usage_window_providers_at(now, WINDOW_7D_MS, None)
            .unwrap();
        assert_eq!(providers_all.len(), 3);
        assert_eq!(providers_all[0].0, "gemini");
        assert_eq!(providers_all[0].1.tokens(), 900);
        assert_eq!(providers_all[0].1.provider.as_deref(), Some("gemini"));
        assert_eq!(providers_all[1].0, "anthropic");
        assert_eq!(providers_all[1].1.tokens(), 400);
        assert_eq!(providers_all[1].1.turns, 3);
        assert_eq!(providers_all[2].0, "openai");
        assert_eq!(providers_all[2].1.tokens(), 300);

        // Project p1 excludes gemini (p2) and orphan (None), and tests tie-break
        // (anthropic 300 tokens / 2 turns before openai 300 tokens / 1 turn).
        let providers_p1 = db
            .usage_window_providers_at(now, WINDOW_7D_MS, Some(&p1))
            .unwrap();
        assert_eq!(providers_p1.len(), 2);
        assert_eq!(providers_p1[0].0, "anthropic");
        assert_eq!(providers_p1[0].1.tokens(), 300);
        assert_eq!(providers_p1[0].1.turns, 2);
        assert_eq!(providers_p1[1].0, "openai");
        assert_eq!(providers_p1[1].1.tokens(), 300);
        assert_eq!(providers_p1[1].1.turns, 1);

        // Live convenience wrappers capture rows created via record_usage.
        let live_db = Db::memory().unwrap();
        let live_pid = live_db.ensure_project(p1_dir.path()).unwrap();
        let live_sid = live_db
            .create_session(&live_pid, "build", "live", None)
            .unwrap();
        live_db
            .record_usage(
                Some(&live_sid),
                "openai",
                "gpt-5",
                12,
                8,
                2,
                0,
                0.05,
                "chat",
            )
            .unwrap();
        let live_sum = live_db
            .usage_window(WINDOW_5H_MS, None, Some(&live_pid))
            .unwrap();
        assert_eq!(live_sum.turns, 1);
        assert_eq!(live_sum.tokens(), 20);
        let live_provs = live_db
            .usage_window_providers(WINDOW_5H_MS, Some(&live_pid))
            .unwrap();
        assert_eq!(live_provs.len(), 1);
        assert_eq!(live_provs[0].0, "openai");
    }
}
