use crate::{Db, PromptHistoryRow, SessionListFilter, SessionScope, SessionSummary};
use freedas_core::Result;
use rusqlite::{Connection, OptionalExtension, params, types::Value as SqlValue};
use std::collections::HashMap;
use std::path::Path;

fn canonical_str(path: &str) -> Option<String> {
    Path::new(path)
        .canonicalize()
        .ok()
        .map(|p| p.to_string_lossy().to_string())
}

fn snippet_from_text(text: &str) -> Option<String> {
    const MAX_CHARS: usize = 160;
    let mut out = String::with_capacity(text.len().min(MAX_CHARS + 3));
    let mut count = 0usize;
    for word in text.split_whitespace() {
        if count > 0 {
            if count >= MAX_CHARS - 1 {
                while count > MAX_CHARS - 1 {
                    out.pop();
                    count -= 1;
                }
                out.push('…');
                return Some(out);
            }
            out.push(' ');
            count += 1;
        }
        for ch in word.chars() {
            if count >= MAX_CHARS {
                out.pop();
                out.push('…');
                return Some(out);
            }
            out.push(ch);
            count += 1;
        }
    }
    (!out.is_empty()).then_some(out)
}

fn has_model_label(model_id: Option<&str>) -> bool {
    model_id.is_some_and(|s| !s.trim().is_empty())
}

fn format_model_label(provider: Option<&str>, model_id: Option<&str>) -> Option<String> {
    let id = model_id.map(str::trim).filter(|s| !s.is_empty())?;
    match provider.map(str::trim).filter(|s| !s.is_empty()) {
        Some(p) if !id.strip_prefix(p).is_some_and(|rest| rest.starts_with('/')) => {
            Some(format!("{p}/{id}"))
        }
        _ => Some(id.to_string()),
    }
}

/// Extract a top-level string field from a JSON object without building a full `Value` tree.
pub(crate) fn extract_json_str_field<'a>(
    data: &'a str,
    target_key: &str,
) -> Option<std::borrow::Cow<'a, str>> {
    struct LenientStr<'de>(Option<std::borrow::Cow<'de, str>>);

    impl<'de> serde::Deserialize<'de> for LenientStr<'de> {
        fn deserialize<D: serde::Deserializer<'de>>(
            deserializer: D,
        ) -> std::result::Result<Self, D::Error> {
            struct V;
            impl<'de> serde::de::Visitor<'de> for V {
                type Value = Option<std::borrow::Cow<'de, str>>;

                fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    f.write_str("any JSON value")
                }

                fn visit_borrowed_str<E: serde::de::Error>(
                    self,
                    v: &'de str,
                ) -> std::result::Result<Self::Value, E> {
                    Ok(Some(std::borrow::Cow::Borrowed(v)))
                }

                fn visit_str<E: serde::de::Error>(
                    self,
                    v: &str,
                ) -> std::result::Result<Self::Value, E> {
                    Ok(Some(std::borrow::Cow::Owned(v.to_owned())))
                }

                fn visit_string<E: serde::de::Error>(
                    self,
                    v: String,
                ) -> std::result::Result<Self::Value, E> {
                    Ok(Some(std::borrow::Cow::Owned(v)))
                }

                fn visit_bool<E>(self, _: bool) -> std::result::Result<Self::Value, E> {
                    Ok(None)
                }

                fn visit_i64<E>(self, _: i64) -> std::result::Result<Self::Value, E> {
                    Ok(None)
                }

                fn visit_u64<E>(self, _: u64) -> std::result::Result<Self::Value, E> {
                    Ok(None)
                }

                fn visit_f64<E>(self, _: f64) -> std::result::Result<Self::Value, E> {
                    Ok(None)
                }

                fn visit_unit<E>(self) -> std::result::Result<Self::Value, E> {
                    Ok(None)
                }

                fn visit_none<E>(self) -> std::result::Result<Self::Value, E> {
                    Ok(None)
                }

                fn visit_some<D2: serde::Deserializer<'de>>(
                    self,
                    deserializer: D2,
                ) -> std::result::Result<Self::Value, D2::Error> {
                    deserializer.deserialize_any(self)
                }

                fn visit_seq<A: serde::de::SeqAccess<'de>>(
                    self,
                    mut seq: A,
                ) -> std::result::Result<Self::Value, A::Error> {
                    while seq.next_element::<serde::de::IgnoredAny>()?.is_some() {}
                    Ok(None)
                }

                fn visit_map<A: serde::de::MapAccess<'de>>(
                    self,
                    mut map: A,
                ) -> std::result::Result<Self::Value, A::Error> {
                    while map
                        .next_entry::<serde::de::IgnoredAny, serde::de::IgnoredAny>()?
                        .is_some()
                    {}
                    Ok(None)
                }
            }
            deserializer.deserialize_any(V).map(LenientStr)
        }
    }

    struct ObjectVisitor<'k>(&'k str);

    impl<'de> serde::de::Visitor<'de> for ObjectVisitor<'_> {
        type Value = Option<std::borrow::Cow<'de, str>>;

        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("a JSON object")
        }

        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut map: A,
        ) -> std::result::Result<Self::Value, A::Error> {
            let mut found = None;
            while let Some(key) = map.next_key::<std::borrow::Cow<'de, str>>()? {
                if key == self.0 {
                    found = map.next_value::<LenientStr<'de>>()?.0;
                } else {
                    map.next_value::<serde::de::IgnoredAny>()?;
                }
            }
            Ok(found)
        }
    }

    let mut de = serde_json::Deserializer::from_str(data);
    let val = serde::Deserializer::deserialize_map(&mut de, ObjectVisitor(target_key)).ok()??;
    de.end().ok()?;
    Some(val)
}

fn parse_preview_row(created_at: i64, rowid: i64, data: &str) -> Option<(i64, i64, String)> {
    let text = extract_json_str_field(data, "text")?;
    let snippet = snippet_from_text(&text)?;
    Some((created_at, rowid, snippet))
}

fn latest_role_preview(
    conn: &Connection,
    session_id: &str,
    role: &str,
) -> Result<Option<(i64, i64, String)>> {
    let row: Option<(i64, i64, String)> = conn
        .query_row(
            "SELECT m.created_at, m.rowid, p.data \
             FROM messages m \
             JOIN parts p ON p.message_id = m.id \
             WHERE m.session_id = ?1 AND m.role = ?2 AND p.kind = 'text' \
               AND json_valid(p.data) \
               AND TRIM(COALESCE(json_extract(p.data, '$.text'), '')) != '' \
             ORDER BY m.created_at DESC, m.rowid DESC, p.idx DESC \
             LIMIT 1",
            params![session_id, role],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((created_at, rowid, data)) = row else {
        return Ok(None);
    };
    Ok(parse_preview_row(created_at, rowid, &data))
}

fn parse_fallback_model(raw: &str) -> Option<String> {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) {
        if let Some(s) = v.as_str() {
            return (!s.trim().is_empty()).then(|| s.trim().to_string());
        }
        let prov = v
            .get("providerID")
            .or_else(|| v.get("provider"))
            .and_then(|x| x.as_str());
        let id = v
            .get("modelID")
            .or_else(|| v.get("id"))
            .or_else(|| v.get("model"))
            .and_then(|x| x.as_str());
        return format_model_label(prov, id);
    }
    Some(raw.to_string())
}

fn fallback_message_model(conn: &Connection, session_id: &str) -> Result<Option<String>> {
    let raw: Option<String> = conn
        .query_row(
            "SELECT model FROM messages \
             WHERE session_id = ?1 AND role = 'assistant' AND model IS NOT NULL AND TRIM(model) != '' \
             ORDER BY created_at DESC, rowid DESC LIMIT 1",
            params![session_id],
            |r| r.get(0),
        )
        .optional()?;
    Ok(raw.as_deref().and_then(parse_fallback_model))
}

struct RawSessionMeta {
    id: String,
    project_id: String,
    parent_id: Option<String>,
    title: String,
    agent: String,
    status: String,
    cwd: String,
    project_root: String,
    git_branch: Option<String>,
    model_provider: Option<String>,
    model_id: Option<String>,
    model_variant: Option<String>,
    archived: bool,
    interactive: bool,
    created_at: i64,
    updated_at: i64,
}

fn assemble_session_summary(
    raw: RawSessionMeta,
    message_count: i64,
    user_msg: Option<(i64, i64, String)>,
    assistant_msg: Option<(i64, i64, String)>,
    fallback_model: Option<String>,
) -> SessionSummary {
    let preview = match (&user_msg, &assistant_msg) {
        (Some(u), Some(a)) => {
            if (a.0, a.1) >= (u.0, u.1) {
                Some(a.2.clone())
            } else {
                Some(u.2.clone())
            }
        }
        (None, Some(a)) => Some(a.2.clone()),
        (Some(u), None) => Some(u.2.clone()),
        (None, None) => None,
    };
    let model = format_model_label(raw.model_provider.as_deref(), raw.model_id.as_deref())
        .or(fallback_model);
    SessionSummary {
        id: raw.id,
        project_id: raw.project_id,
        parent_id: raw.parent_id,
        title: raw.title,
        agent: raw.agent,
        status: raw.status,
        cwd: raw.cwd,
        project_root: raw.project_root,
        git_branch: raw.git_branch,
        model,
        model_provider: raw.model_provider,
        model_id: raw.model_id,
        model_variant: raw.model_variant,
        archived: raw.archived,
        interactive: raw.interactive,
        message_count: usize::try_from(message_count).unwrap_or(0),
        last_user_preview: user_msg.map(|u| u.2),
        last_assistant_preview: assistant_msg.map(|a| a.2),
        preview,
        created_at: raw.created_at,
        updated_at: raw.updated_at,
    }
}

fn enrich_session_summary(conn: &Connection, raw: RawSessionMeta) -> Result<SessionSummary> {
    let message_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM messages WHERE session_id = ?1",
        params![raw.id],
        |r| r.get(0),
    )?;
    let user_msg = latest_role_preview(conn, &raw.id, "user")?;
    let assistant_msg = latest_role_preview(conn, &raw.id, "assistant")?;
    let fallback_model = if !has_model_label(raw.model_id.as_deref()) {
        fallback_message_model(conn, &raw.id)?
    } else {
        None
    };
    Ok(assemble_session_summary(
        raw,
        message_count,
        user_msg,
        assistant_msg,
        fallback_model,
    ))
}

fn sql_placeholders(count: usize) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(count.saturating_mul(5));
    for i in 1..=count {
        if i > 1 {
            out.push_str(", ");
        }
        let _ = write!(out, "?{i}");
    }
    out
}

fn enrich_session_summaries(
    conn: &Connection,
    raws: Vec<RawSessionMeta>,
) -> Result<Vec<SessionSummary>> {
    if raws.is_empty() {
        return Ok(Vec::new());
    }
    if raws.len() == 1 {
        let one = raws.into_iter().next().expect("single row");
        return Ok(vec![enrich_session_summary(conn, one)?]);
    }

    const BATCH_SIZE: usize = 250;
    let mut counts: HashMap<String, i64> = HashMap::with_capacity(raws.len());
    let mut user_previews: HashMap<String, (i64, i64, String)> = HashMap::with_capacity(raws.len());
    let mut assistant_previews: HashMap<String, (i64, i64, String)> =
        HashMap::with_capacity(raws.len());
    let mut fallback_models: HashMap<String, String> = HashMap::new();

    for chunk in raws.chunks(BATCH_SIZE) {
        let placeholders = sql_placeholders(chunk.len());
        let id_params: Vec<SqlValue> = chunk.iter().map(|r| SqlValue::Text(r.id.clone())).collect();

        let count_sql = format!(
            "SELECT session_id, COUNT(*) FROM messages WHERE session_id IN ({placeholders}) GROUP BY session_id"
        );
        {
            let mut stmt = conn.prepare(&count_sql)?;
            let mut rows = stmt.query(rusqlite::params_from_iter(id_params.iter()))?;
            while let Some(r) = rows.next()? {
                counts.insert(r.get(0)?, r.get(1)?);
            }
        }

        let preview_sql = format!(
            "SELECT session_id, role, created_at, msg_rowid, data \
             FROM ( \
                 SELECT m.session_id, m.role, m.created_at, m.rowid AS msg_rowid, p.data, \
                        ROW_NUMBER() OVER ( \
                            PARTITION BY m.session_id, m.role \
                            ORDER BY m.created_at DESC, m.rowid DESC, p.idx DESC \
                        ) AS rn \
                 FROM messages m \
                 JOIN parts p ON p.message_id = m.id \
                 WHERE m.session_id IN ({placeholders}) \
                   AND m.role IN ('user', 'assistant') \
                   AND p.kind = 'text' \
                   AND json_valid(p.data) \
                   AND TRIM(COALESCE(json_extract(p.data, '$.text'), '')) != '' \
             ) \
             WHERE rn = 1"
        );
        {
            let mut stmt = conn.prepare(&preview_sql)?;
            let mut rows = stmt.query(rusqlite::params_from_iter(id_params.iter()))?;
            while let Some(r) = rows.next()? {
                let sid: String = r.get(0)?;
                let role: String = r.get(1)?;
                let created_at: i64 = r.get(2)?;
                let msg_rowid: i64 = r.get(3)?;
                let data: String = r.get(4)?;
                if let Some(parsed) = parse_preview_row(created_at, msg_rowid, &data) {
                    if role == "user" {
                        user_previews.insert(sid, parsed);
                    } else {
                        assistant_previews.insert(sid, parsed);
                    }
                }
            }
        }

        let fallback_ids: Vec<SqlValue> = chunk
            .iter()
            .filter(|r| !has_model_label(r.model_id.as_deref()))
            .map(|r| SqlValue::Text(r.id.clone()))
            .collect();
        if !fallback_ids.is_empty() {
            let fb_placeholders = sql_placeholders(fallback_ids.len());
            let fb_sql = format!(
                "SELECT session_id, model \
                 FROM ( \
                     SELECT session_id, model, \
                            ROW_NUMBER() OVER ( \
                                PARTITION BY session_id \
                                ORDER BY created_at DESC, rowid DESC \
                            ) AS rn \
                     FROM messages \
                     WHERE session_id IN ({fb_placeholders}) \
                       AND role = 'assistant' \
                       AND model IS NOT NULL \
                       AND TRIM(model) != '' \
                 ) \
                 WHERE rn = 1"
            );
            let mut stmt = conn.prepare(&fb_sql)?;
            let mut rows = stmt.query(rusqlite::params_from_iter(fallback_ids.iter()))?;
            while let Some(r) = rows.next()? {
                let sid: String = r.get(0)?;
                let raw_model: String = r.get(1)?;
                if let Some(label) = parse_fallback_model(&raw_model) {
                    fallback_models.insert(sid, label);
                }
            }
        }
    }

    let mut out = Vec::with_capacity(raws.len());
    for raw in raws {
        let message_count = counts.get(&raw.id).copied().unwrap_or(0);
        let user_msg = user_previews.remove(&raw.id);
        let assistant_msg = assistant_previews.remove(&raw.id);
        let fallback_model = fallback_models.remove(&raw.id);
        out.push(assemble_session_summary(
            raw,
            message_count,
            user_msg,
            assistant_msg,
            fallback_model,
        ));
    }
    Ok(out)
}

impl Db {
    pub fn record_snapshot(
        &self,
        session_id: &str,
        message_id: &str,
        commit_sha: &str,
    ) -> Result<String> {
        super::check_commit_sha(commit_sha)?;
        let id = format!("snp_{}", ulid::Ulid::generate());
        let now = freedas_core::paths::now_ms();
        self.lock().execute(
            "INSERT INTO snapshots (id, session_id, message_id, commit_sha, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, session_id, message_id, commit_sha, now],
        )?;
        Ok(id)
    }

    pub fn last_snapshot(&self, session_id: &str, message_id: &str) -> Result<Option<String>> {
        Ok(self
            .lock()
            .query_row(
                "SELECT commit_sha FROM snapshots WHERE session_id = ?1 AND message_id = ?2 ORDER BY created_at DESC, rowid DESC LIMIT 1",
                params![session_id, message_id],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Delete snapshot rows beyond the newest `keep_latest` for the session
    /// (newest first by `created_at, rowid`), returning rows removed.
    /// Snapshot captures are capped per session by the caller, but without
    /// this the `snapshots` table grows forever. Object pruning (`git gc`)
    /// stays with the session owner, which owns the shadow repo on disk;
    /// this only trims the DB rows. Intended to run after each snapshot
    /// capture — currently unwired, safe to call standalone.
    pub fn prune_snapshots(&self, session_id: &str, keep_latest: usize) -> Result<u64> {
        let n = self.lock().execute(
            "DELETE FROM snapshots WHERE session_id = ?1 AND id NOT IN \
             (SELECT id FROM snapshots WHERE session_id = ?1 \
              ORDER BY created_at DESC, rowid DESC LIMIT ?2)",
            params![session_id, super::limit_i64(keep_latest)],
        )?;
        Ok(n as u64)
    }

    pub fn rename_session(&self, session_id: &str, title: &str) -> Result<()> {
        self.lock().execute(
            "UPDATE sessions SET title = ?1, updated_at = ?2 WHERE id = ?3",
            params![title, freedas_core::paths::now_ms(), session_id],
        )?;
        Ok(())
    }

    /// Copy a session and its transcript into a new session in one transaction.
    /// Parts keep their original timestamps; usage up to the fork point moves
    /// with the copied turns.
    pub fn fork_session(
        &self,
        project_id: &str,
        session_id: &str,
        up_to_message: Option<&str>,
    ) -> Result<String> {
        let mut conn = self.lock();
        let tx = conn.transaction()?;
        let payload = fork_collect(&tx, session_id, up_to_message)?;
        let new_id = fork_insert(&tx, project_id, Some(session_id), payload)?;
        tx.commit()?;
        Ok(new_id)
    }

    /// Fork `session_id` from `self` into `dest` (for example seeding an
    /// in-memory ephemeral run from a persistent session).
    pub fn fork_session_to(
        &self,
        dest: &Db,
        dest_project_id: &str,
        session_id: &str,
        up_to_message: Option<&str>,
    ) -> Result<String> {
        if std::ptr::eq(self, dest) {
            return self.fork_session(dest_project_id, session_id, up_to_message);
        }
        let payload = {
            let src = self.lock();
            fork_collect(&src, session_id, up_to_message)?
        };
        let mut dst = dest.lock();
        let tx = dst.transaction()?;
        let new_id = fork_insert(&tx, dest_project_id, None, payload)?;
        tx.commit()?;
        Ok(new_id)
    }

    /// Record the active git branch on a session's metadata JSON.
    pub fn set_session_git_branch(&self, session_id: &str, branch: &str) -> Result<bool> {
        let clean = branch.trim();
        if clean.is_empty() || clean == "none" {
            return Ok(false);
        }
        let updated = self.lock().execute(
            "UPDATE sessions SET metadata = json_set(CASE WHEN json_valid(metadata) THEN metadata ELSE '{}' END, '$.git_branch', ?1) WHERE id = ?2",
            params![clean, session_id],
        )?;
        Ok(updated > 0)
    }

    /// Record the native Antigravity ACP session identifier on a session's
    /// metadata JSON so follow-up turns resume Antigravity's native state.
    pub fn set_session_antigravity_id(
        &self,
        session_id: &str,
        agy_session_id: &str,
    ) -> Result<bool> {
        let clean = agy_session_id.trim();
        if clean.is_empty() {
            return Ok(false);
        }
        let updated = self.lock().execute(
            "UPDATE sessions SET metadata = json_set(CASE WHEN json_valid(metadata) THEN metadata ELSE '{}' END, '$.antigravity_session_id', ?1) WHERE id = ?2",
            params![clean, session_id],
        )?;
        Ok(updated > 0)
    }

    /// Return the linked native Antigravity ACP session identifier, if any.
    pub fn session_antigravity_id(&self, session_id: &str) -> Result<Option<String>> {
        let conn = self.lock();
        let meta: Option<String> = conn
            .query_row(
                "SELECT metadata FROM sessions WHERE id = ?1",
                params![session_id],
                |r| r.get(0),
            )
            .optional()?;
        let Some(raw) = meta else {
            return Ok(None);
        };
        Ok(serde_json::from_str::<serde_json::Value>(&raw)
            .ok()
            .and_then(|v| {
                v.get("antigravity_session_id")
                    .and_then(|s| s.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
            }))
    }

    /// Create a session with optional working directory and interactive flag.
    pub fn create_session_with(
        &self,
        project_id: &str,
        agent: &str,
        title: &str,
        workspace: Option<&str>,
        cwd: Option<&str>,
        interactive: bool,
    ) -> Result<String> {
        let id = format!("ses_{}", ulid::Ulid::generate());
        let now = freedas_core::paths::now_ms();
        let cwd_clean = cwd.map(str::trim).filter(|s| !s.is_empty());
        self.lock().execute(
            "INSERT INTO sessions (id, project_id, title, agent, workspace_id, status, cwd, interactive, created_at, updated_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, 'idle', ?6, ?7, ?8, ?8)",
            params![
                id,
                project_id,
                title,
                agent,
                workspace,
                cwd_clean,
                i64::from(interactive),
                now
            ],
        )?;
        Ok(id)
    }

    /// Update a session's recorded working directory.
    pub fn set_session_cwd(&self, session_id: &str, cwd: &str) -> Result<bool> {
        let updated = self.lock().execute(
            "UPDATE sessions SET cwd = ?1, updated_at = ?2 WHERE id = ?3",
            params![cwd, freedas_core::paths::now_ms(), session_id],
        )?;
        Ok(updated > 0)
    }

    /// Mark whether a session is interactive (`true`) or headless/non-interactive (`false`).
    pub fn set_session_interactive(&self, session_id: &str, interactive: bool) -> Result<bool> {
        let updated = self.lock().execute(
            "UPDATE sessions SET interactive = ?1, updated_at = ?2 WHERE id = ?3",
            params![
                i64::from(interactive),
                freedas_core::paths::now_ms(),
                session_id
            ],
        )?;
        Ok(updated > 0)
    }

    /// Rename a session and report whether a row matched `session_id`.
    pub fn try_rename_session(&self, session_id: &str, title: &str) -> Result<bool> {
        let updated = self.lock().execute(
            "UPDATE sessions SET title = ?1, updated_at = ?2 WHERE id = ?3",
            params![title, freedas_core::paths::now_ms(), session_id],
        )?;
        Ok(updated > 0)
    }

    /// Record a submitted prompt for cross-session history recall (`Up` / `Ctrl+R` / `Ctrl+S`).
    /// Blank prompts are ignored (`Ok(0)`). Consecutive identical prompts in the same `cwd`
    /// bump the existing entry's timestamp rather than inserting duplicates.
    pub fn record_prompt_history(
        &self,
        project_id: Option<&str>,
        cwd: &str,
        prompt_text: &str,
    ) -> Result<i64> {
        if prompt_text.trim().is_empty() {
            return Ok(0);
        }
        let pid = project_id.map(str::trim).filter(|s| !s.is_empty());
        let now = freedas_core::paths::now_ms();
        let conn = self.lock();
        self.ensure_prompt_history_schema(&conn)?;
        let latest: Option<(i64, String, String)> = conn
            .query_row(
                "SELECT id, cwd, prompt_text FROM prompt_history ORDER BY created_at DESC, id DESC LIMIT 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        if let Some((prev_id, prev_cwd, prev_text)) = latest
            && prev_text == prompt_text
            && prev_cwd == cwd
        {
            conn.execute(
                "UPDATE prompt_history SET created_at = ?1, project_id = COALESCE(?2, project_id) WHERE id = ?3",
                params![now, pid, prev_id],
            )?;
            return Ok(prev_id);
        }
        conn.execute(
            "INSERT INTO prompt_history (project_id, cwd, prompt_text, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![pid, cwd, prompt_text, now],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// List recent prompt history newest-first, optionally scoped to a `project_id` or `cwd`.
    pub fn list_prompt_history(
        &self,
        limit: usize,
        project_filter: Option<&str>,
    ) -> Result<Vec<PromptHistoryRow>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let lim = super::limit_i64(limit);
        let filter = project_filter.map(str::trim).filter(|s| !s.is_empty());
        let conn = self.lock();
        self.ensure_prompt_history_schema(&conn)?;
        let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<PromptHistoryRow> {
            Ok(PromptHistoryRow {
                id: r.get(0)?,
                project_id: r.get(1)?,
                cwd: r.get(2)?,
                prompt_text: r.get(3)?,
                created_at: r.get(4)?,
            })
        };
        let rows = match filter {
            Some(f) => {
                let canon = canonical_str(f);
                let mut stmt = conn.prepare(
                    "SELECT id, project_id, cwd, prompt_text, created_at \
                     FROM prompt_history \
                     WHERE project_id = ?1 OR cwd = ?1 OR (?2 IS NOT NULL AND cwd = ?2) \
                     ORDER BY created_at DESC, id DESC LIMIT ?3",
                )?;
                stmt.query_map(params![f, canon, lim], map_row)?
                    .collect::<std::result::Result<Vec<_>, rusqlite::Error>>()?
            }
            None => {
                let mut stmt = conn.prepare(
                    "SELECT id, project_id, cwd, prompt_text, created_at \
                     FROM prompt_history \
                     ORDER BY created_at DESC, id DESC LIMIT ?1",
                )?;
                stmt.query_map(params![lim], map_row)?
                    .collect::<std::result::Result<Vec<_>, rusqlite::Error>>()?
            }
        };
        Ok(rows)
    }

    /// Case-insensitive substring search across cross-session prompt history, newest-first.
    pub fn search_prompt_history(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<PromptHistoryRow>> {
        self.search_prompt_history_in(query, limit, None)
    }

    /// Case-insensitive substring search in prompt history, optionally scoped to a `project_id` or `cwd`.
    pub fn search_prompt_history_in(
        &self,
        query: &str,
        limit: usize,
        project_filter: Option<&str>,
    ) -> Result<Vec<PromptHistoryRow>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.list_prompt_history(limit, project_filter);
        }
        let lim = super::limit_i64(limit);
        let filter = project_filter.map(str::trim).filter(|s| !s.is_empty());
        let conn = self.lock();
        self.ensure_prompt_history_schema(&conn)?;
        let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<PromptHistoryRow> {
            Ok(PromptHistoryRow {
                id: r.get(0)?,
                project_id: r.get(1)?,
                cwd: r.get(2)?,
                prompt_text: r.get(3)?,
                created_at: r.get(4)?,
            })
        };
        let rows = match filter {
            Some(f) => {
                let canon = canonical_str(f);
                let mut stmt = conn.prepare(
                    "SELECT id, project_id, cwd, prompt_text, created_at \
                     FROM prompt_history \
                     WHERE INSTR(LOWER(prompt_text), ?1) > 0 \
                       AND (project_id = ?2 OR cwd = ?2 OR (?3 IS NOT NULL AND cwd = ?3)) \
                     ORDER BY created_at DESC, id DESC LIMIT ?4",
                )?;
                stmt.query_map(params![q, f, canon, lim], map_row)?
                    .collect::<std::result::Result<Vec<_>, rusqlite::Error>>()?
            }
            None => {
                let mut stmt = conn.prepare(
                    "SELECT id, project_id, cwd, prompt_text, created_at \
                     FROM prompt_history \
                     WHERE INSTR(LOWER(prompt_text), ?1) > 0 \
                     ORDER BY created_at DESC, id DESC LIMIT ?2",
                )?;
                stmt.query_map(params![q, lim], map_row)?
                    .collect::<std::result::Result<Vec<_>, rusqlite::Error>>()?
            }
        };
        Ok(rows)
    }

    /// Rich paginated session listing for `resume_picker` and CLI filtering.
    pub fn query_sessions(&self, filter: &SessionListFilter) -> Result<Vec<SessionSummary>> {
        self.query_sessions_ordered(filter, super::SessionOrder::UpdatedDesc)
    }

    pub fn query_sessions_ordered(
        &self,
        filter: &SessionListFilter,
        order: super::SessionOrder,
    ) -> Result<Vec<SessionSummary>> {
        if filter.limit == 0 {
            return Ok(Vec::new());
        }
        let mut conditions: Vec<String> = Vec::new();
        let mut bind: Vec<SqlValue> = Vec::new();
        let mut push_param = |v: SqlValue| -> usize {
            bind.push(v);
            bind.len()
        };

        match &filter.scope {
            SessionScope::All => {}
            SessionScope::Project(pid) => {
                let p1 = push_param(SqlValue::Text(pid.clone()));
                conditions.push(format!("s.project_id = ?{p1}"));
            }
            SessionScope::Cwd(cwd) => {
                let p1 = push_param(SqlValue::Text(cwd.clone()));
                if let Some(canon) = canonical_str(cwd).filter(|c| c != cwd) {
                    let p2 = push_param(SqlValue::Text(canon));
                    conditions.push(format!(
                        "(COALESCE(NULLIF(s.cwd, ''), p.root) IN (?{p1}, ?{p2}) \
                         OR COALESCE(NULLIF(s.cwd, ''), p.canonical) IN (?{p1}, ?{p2}))"
                    ));
                } else {
                    conditions.push(format!(
                        "(COALESCE(NULLIF(s.cwd, ''), p.root) = ?{p1} \
                         OR COALESCE(NULLIF(s.cwd, ''), p.canonical) = ?{p1})"
                    ));
                }
            }
        }

        if filter.only_archived {
            conditions.push("s.archived = 1".to_string());
        } else if !filter.include_archived {
            conditions.push("s.archived = 0".to_string());
        }

        if !filter.include_non_interactive {
            conditions.push(
                "s.interactive != 0 AND s.parent_id IS NULL \
                 AND COALESCE(json_extract(s.metadata, '$.non_interactive'), 0) = 0"
                    .to_string(),
            );
        }

        if let Some(q) = filter
            .search
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let pq = push_param(SqlValue::Text(q.to_lowercase()));
            conditions.push(format!(
                "(INSTR(LOWER(s.title), ?{pq}) > 0 \
                 OR INSTR(LOWER(s.id), ?{pq}) > 0 \
                 OR INSTR(LOWER(COALESCE(NULLIF(s.cwd, ''), p.root)), ?{pq}) > 0 \
                 OR INSTR(LOWER(COALESCE(s.model_provider, '')), ?{pq}) > 0 \
                 OR INSTR(LOWER(COALESCE(s.model_id, '')), ?{pq}) > 0 \
                 OR INSTR(LOWER(s.agent), ?{pq}) > 0 \
                 OR (json_valid(s.metadata) AND INSTR(LOWER(COALESCE(json_extract(s.metadata, '$.git_branch'), '')), ?{pq}) > 0) \
                 OR EXISTS (SELECT 1 FROM parts pt WHERE pt.session_id = s.id AND pt.kind = 'text' \
                    AND json_valid(pt.data) AND INSTR(LOWER(COALESCE(json_extract(pt.data, '$.text'), '')), ?{pq}) > 0))"
            ));
        }

        let where_sql = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };
        let p_limit = push_param(SqlValue::Integer(super::limit_i64(filter.limit)));
        let p_offset = push_param(SqlValue::Integer(super::limit_i64(filter.offset)));
        let order_sql = match order {
            super::SessionOrder::UpdatedDesc => "s.updated_at DESC, s.rowid DESC",
            super::SessionOrder::CreatedDesc => "s.created_at DESC, s.id DESC",
        };
        let sql = format!(
            "SELECT s.id, s.project_id, s.parent_id, s.title, s.agent, s.status, \
                    COALESCE(NULLIF(s.cwd, ''), p.root), p.root, \
                    NULLIF(json_extract(s.metadata, '$.git_branch'), ''), \
                    s.model_provider, s.model_id, s.model_variant, s.archived, s.interactive, \
                    s.created_at, s.updated_at \
             FROM sessions s \
             JOIN projects p ON p.id = s.project_id \
             {where_sql} \
             ORDER BY {order_sql} \
             LIMIT ?{p_limit} OFFSET ?{p_offset}"
        );

        let conn = self.lock();
        let raw_rows: Vec<RawSessionMeta> = {
            let mut stmt = conn.prepare(&sql)?;
            stmt.query_map(rusqlite::params_from_iter(bind.iter()), |r| {
                Ok(RawSessionMeta {
                    id: r.get(0)?,
                    project_id: r.get(1)?,
                    parent_id: r.get(2)?,
                    title: r.get(3)?,
                    agent: r.get(4)?,
                    status: r.get(5)?,
                    cwd: r.get(6)?,
                    project_root: r.get(7)?,
                    git_branch: r.get(8)?,
                    model_provider: r.get(9)?,
                    model_id: r.get(10)?,
                    model_variant: r.get(11)?,
                    archived: r.get::<_, i64>(12)? != 0,
                    interactive: r.get::<_, i64>(13)? != 0,
                    created_at: r.get(14)?,
                    updated_at: r.get(15)?,
                })
            })?
            .collect::<std::result::Result<Vec<_>, rusqlite::Error>>()?
        };

        enrich_session_summaries(&conn, raw_rows)
    }

    /// Look up any session by ID across all projects (regardless of archived/interactive status),
    /// returning its full summary including `cwd` and `project_root` so callers can handle CWD mismatches.
    pub fn get_session_any_project(&self, id: &str) -> Result<Option<SessionSummary>> {
        if id.trim().is_empty() {
            return Ok(None);
        }
        let conn = self.lock();
        let raw: Option<RawSessionMeta> = conn
            .query_row(
                "SELECT s.id, s.project_id, s.parent_id, s.title, s.agent, s.status, \
                        COALESCE(NULLIF(s.cwd, ''), p.root), p.root, \
                        NULLIF(json_extract(s.metadata, '$.git_branch'), ''), \
                        s.model_provider, s.model_id, s.model_variant, s.archived, s.interactive, \
                        s.created_at, s.updated_at \
                 FROM sessions s \
                 JOIN projects p ON p.id = s.project_id \
                 WHERE s.id = ?1",
                params![id],
                |r| {
                    Ok(RawSessionMeta {
                        id: r.get(0)?,
                        project_id: r.get(1)?,
                        parent_id: r.get(2)?,
                        title: r.get(3)?,
                        agent: r.get(4)?,
                        status: r.get(5)?,
                        cwd: r.get(6)?,
                        project_root: r.get(7)?,
                        git_branch: r.get(8)?,
                        model_provider: r.get(9)?,
                        model_id: r.get(10)?,
                        model_variant: r.get(11)?,
                        archived: r.get::<_, i64>(12)? != 0,
                        interactive: r.get::<_, i64>(13)? != 0,
                        created_at: r.get(14)?,
                        updated_at: r.get(15)?,
                    })
                },
            )
            .optional()?;
        raw.map(|r| enrich_session_summary(&conn, r)).transpose()
    }
}

type ForkPart = (i64, String, String, i64);
type ForkMessage = (
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
    i64,
    Vec<ForkPart>,
);
type ForkUsage = (
    Option<String>,
    String,
    String,
    i64,
    i64,
    i64,
    i64,
    f64,
    String,
    i64,
);

struct ForkPayload {
    title: String,
    agent: String,
    workspace_id: Option<String>,
    cwd: Option<String>,
    metadata: String,
    messages: Vec<ForkMessage>,
    usage: Vec<ForkUsage>,
    snapshots: Vec<(String, String, i64)>,
    permissions: Vec<(String, String, String, i64)>,
}

fn fork_collect(
    conn: &Connection,
    session_id: &str,
    up_to_message: Option<&str>,
) -> Result<ForkPayload> {
    let (title, agent, workspace_id, cwd, metadata): (
        String,
        String,
        Option<String>,
        Option<String>,
        String,
    ) = conn.query_row(
        "SELECT title, agent, workspace_id, cwd, metadata FROM sessions WHERE id = ?1",
        params![session_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
    )?;
    // (created_at, rowid) identifies the boundary; timestamps alone collide.
    let cutoff: Option<(i64, i64)> = match up_to_message {
        Some(upto) => Some(conn.query_row(
            "SELECT created_at, rowid FROM messages WHERE id = ?1 AND session_id = ?2",
            params![upto, session_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?),
        None => None,
    };
    type MessageRow = (
        String,
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
        i64,
        i64,
    );
    let raw_msgs: Vec<MessageRow> = {
        let mut stmt = conn.prepare(
            "SELECT id, role, model, usage, error, metadata, created_at, rowid FROM messages WHERE session_id = ?1 ORDER BY created_at, rowid",
        )?;
        stmt.query_map(params![session_id], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?
    };
    let mut parts_by_msg: HashMap<String, Vec<ForkPart>> = HashMap::new();
    {
        let mut part_stmt = conn.prepare(
            "SELECT message_id, idx, kind, data, created_at FROM parts WHERE session_id = ?1 ORDER BY message_id, idx",
        )?;
        let mut rows = part_stmt.query(params![session_id])?;
        while let Some(r) = rows.next()? {
            let mid: String = r.get(0)?;
            parts_by_msg
                .entry(mid)
                .or_default()
                .push((r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?));
        }
    }
    let mut messages = Vec::new();
    for (old_id, role, model, usage, error, msg_meta, created_at, rowid) in raw_msgs {
        if let Some((at, boundary)) = cutoff
            && (created_at > at || (created_at == at && rowid > boundary))
        {
            continue;
        }
        let parts = parts_by_msg.remove(&old_id).unwrap_or_default();
        messages.push((
            old_id, role, model, usage, error, msg_meta, created_at, parts,
        ));
    }
    // Usage rows carry no message id and are written just after their
    // message, so the fork keeps everything before the *next* message.
    // `(created_at, rowid)` breaks timestamp ties the same way messages do.
    let usage_cutoff: (i64, i64) = match cutoff {
        Some((at, boundary)) => conn
            .query_row(
                "SELECT created_at, rowid FROM messages WHERE session_id = ?1 AND (created_at > ?2 OR (created_at = ?2 AND rowid > ?3)) ORDER BY created_at, rowid LIMIT 1",
                params![session_id, at, boundary],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok()
            .unwrap_or((i64::MAX, i64::MAX)),
        None => (i64::MAX, i64::MAX),
    };
    let usage = {
        let mut stmt = conn.prepare(
            "SELECT workspace_id, provider, model, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, cost_usd, kind, created_at FROM usage WHERE session_id = ?1 AND (created_at < ?2 OR (created_at = ?2 AND rowid < ?3)) ORDER BY created_at, rowid",
        )?;
        stmt.query_map(params![session_id, usage_cutoff.0, usage_cutoff.1], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
                r.get(8)?,
                r.get(9)?,
            ))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?
    };
    let snapshots = {
        let mut stmt = conn.prepare(
            "SELECT message_id, commit_sha, created_at FROM snapshots WHERE session_id = ?1 ORDER BY created_at, rowid",
        )?;
        stmt.query_map(params![session_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?
    };
    let permissions = {
        let mut stmt = conn.prepare(
            "SELECT action, resource, effect, created_at FROM permissions WHERE session_id = ?1 AND scope = 'session' ORDER BY created_at, rowid",
        )?;
        stmt.query_map(params![session_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?
    };
    Ok(ForkPayload {
        title,
        agent,
        workspace_id,
        cwd,
        metadata,
        messages,
        usage,
        snapshots,
        permissions,
    })
}

fn fork_insert(
    tx: &rusqlite::Transaction<'_>,
    project_id: &str,
    parent_id: Option<&str>,
    payload: ForkPayload,
) -> Result<String> {
    let new_id = format!("ses_{}", ulid::Ulid::generate());
    let now = freedas_core::paths::now_ms();
    tx.execute(
        "INSERT INTO sessions (id, project_id, parent_id, title, agent, workspace_id, status, cwd, metadata, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'idle', ?7, ?8, ?9, ?9)",
        params![
            new_id,
            project_id,
            parent_id,
            format!("{} (fork)", payload.title),
            payload.agent,
            payload.workspace_id,
            payload.cwd,
            payload.metadata,
            now
        ],
    )?;
    let mut msg_map: HashMap<String, String> = HashMap::with_capacity(payload.messages.len());
    let mut new_mids: Vec<String> = Vec::with_capacity(payload.messages.len());
    for (old_id, ..) in &payload.messages {
        let new_msg = format!("msg_{}", ulid::Ulid::generate());
        msg_map.insert(old_id.clone(), new_msg.clone());
        new_mids.push(new_msg);
    }
    for (new_msg, (_old_id, role, model, usage, error, metadata, created_at, parts)) in
        new_mids.into_iter().zip(payload.messages)
    {
        let remapped_meta = super::remap_compaction_metadata(&metadata, &msg_map);
        tx.execute(
            "INSERT INTO messages (id, session_id, role, model, usage, error, metadata, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                new_msg,
                new_id,
                role,
                model,
                usage,
                error,
                remapped_meta.as_ref(),
                created_at
            ],
        )?;
        for (idx, kind, data, part_at) in parts {
            let new_part = format!("prt_{}", ulid::Ulid::generate());
            tx.execute(
                "INSERT INTO parts (id, session_id, message_id, idx, kind, data, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![new_part, new_id, new_msg, idx, kind, data, part_at],
            )?;
        }
    }
    for (ws, provider, model, input, output, cache_read, cache_write, cost, kind, created_at) in
        payload.usage
    {
        tx.execute(
            "INSERT INTO usage (id, session_id, workspace_id, provider, model, input_tokens, output_tokens, cache_read_tokens, cache_write_tokens, cost_usd, kind, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                format!("usg_{}", ulid::Ulid::generate()),
                new_id,
                ws,
                provider,
                model,
                input,
                output,
                cache_read,
                cache_write,
                cost,
                kind,
                created_at
            ],
        )?;
    }
    // Snapshots point at messages, so remap them onto the forked copies;
    // snapshots past the fork point have no mapped message and stay behind.
    for (old_mid, commit_sha, created_at) in payload.snapshots {
        if let Some(new_mid) = msg_map.get(&old_mid) {
            tx.execute(
                "INSERT INTO snapshots (id, session_id, message_id, commit_sha, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    format!("snp_{}", ulid::Ulid::generate()),
                    new_id,
                    new_mid,
                    commit_sha,
                    created_at
                ],
            )?;
        }
    }
    // Session-scoped permission rows follow the fork with a remapped session
    // id. `redo_stack` is transient and intentionally not copied.
    for (action, resource, effect, created_at) in payload.permissions {
        tx.execute(
            "INSERT INTO permissions (id, session_id, action, resource, effect, scope, created_at) VALUES (?1, ?2, ?3, ?4, ?5, 'session', ?6)",
            params![
                format!("prm_{}", ulid::Ulid::generate()),
                new_id,
                action,
                resource,
                effect,
                created_at
            ],
        )?;
    }
    Ok(new_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snippet_from_text_collapses_whitespace_and_caps_at_boundary() {
        assert_eq!(snippet_from_text("   \n\t  "), None);
        assert_eq!(
            snippet_from_text("  hello\n\t  world  ").as_deref(),
            Some("hello world")
        );
        let exact = "a".repeat(160);
        assert_eq!(snippet_from_text(&exact).as_deref(), Some(exact.as_str()));

        let one_over = "a".repeat(161);
        let expected = format!("{}…", "a".repeat(159));
        assert_eq!(snippet_from_text(&one_over), Some(expected.clone()));

        let space_over = format!("{} x", "a".repeat(159));
        assert_eq!(snippet_from_text(&space_over), Some(expected.clone()));

        let exact_then_word = format!("{} x", "a".repeat(160));
        assert_eq!(snippet_from_text(&exact_then_word), Some(expected));

        let unicode_over = "あ".repeat(161);
        assert_eq!(
            snippet_from_text(&unicode_over),
            Some(format!("{}…", "あ".repeat(159)))
        );
    }

    #[test]
    fn format_model_label_handles_prefixed_and_unprefixed_ids() {
        assert_eq!(
            format_model_label(Some("openai"), Some("gpt-5")).as_deref(),
            Some("openai/gpt-5")
        );
        assert_eq!(
            format_model_label(Some("openai"), Some("openai/gpt-5")).as_deref(),
            Some("openai/gpt-5")
        );
        assert_eq!(
            format_model_label(Some("openai"), Some("open/gpt-5")).as_deref(),
            Some("openai/open/gpt-5")
        );
        assert_eq!(
            format_model_label(None, Some("claude-4")).as_deref(),
            Some("claude-4")
        );
        assert_eq!(format_model_label(Some("openai"), Some("  ")), None);
    }

    #[test]
    fn sql_placeholders_formats_sequence() {
        assert_eq!(sql_placeholders(0), "");
        assert_eq!(sql_placeholders(1), "?1");
        assert_eq!(sql_placeholders(3), "?1, ?2, ?3");
    }

    #[test]
    fn extract_json_str_field_handles_borrowed_escaped_and_non_string_values() {
        let plain = r#"{"extra":{"deep":[1,2,3]},"text":"hello world","flag":true}"#;
        let borrowed = extract_json_str_field(plain, "text").unwrap();
        assert!(matches!(
            borrowed,
            std::borrow::Cow::Borrowed("hello world")
        ));

        let escaped = r#"{"text":"line1\nline2"}"#;
        let owned = extract_json_str_field(escaped, "text").unwrap();
        assert_eq!(owned.as_ref(), "line1\nline2");

        let dup = r#"{"text":"first","text":"second"}"#;
        assert_eq!(
            extract_json_str_field(dup, "text").as_deref(),
            Some("second")
        );

        assert_eq!(extract_json_str_field(r#"{"text":123}"#, "text"), None);
        assert_eq!(extract_json_str_field(r#"{"text":null}"#, "text"), None);
        assert_eq!(extract_json_str_field(r#"{"text":["a"]}"#, "text"), None);
        assert_eq!(extract_json_str_field(r#"["text"]"#, "text"), None);
        assert_eq!(
            extract_json_str_field(r#"{"text":"ok"} trailing"#, "text"),
            None
        );
    }
}
