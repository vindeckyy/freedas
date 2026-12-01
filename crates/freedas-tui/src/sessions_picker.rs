//! Upgraded session browser (`Ctrl+K`, `/resume`, `/fork`, `/sessions`) with
//! scope filtering, active/archived views, pagination, inline rename, delete
//! confirmation, and lazy live transcript preview.

use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use freedas_db::{Db, SessionListFilter, SessionScope, SessionSummary};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use unicode_width::UnicodeWidthStr;

use crate::approval::{TextField, sanitize_text, truncate_display};
use crate::composer::wrap_words;
use crate::onboarding::center_truncate_path;
use crate::style;
use crate::view::centered;

pub(crate) const PAGE_SIZE: usize = 25;
const PREVIEW_TAIL_MESSAGES: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum PickerScope {
    #[default]
    Cwd,
    Repo,
    All,
}

impl PickerScope {
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Cwd => Self::Repo,
            Self::Repo => Self::All,
            Self::All => Self::Cwd,
        }
    }

    pub(crate) fn prev(self) -> Self {
        match self {
            Self::Cwd => Self::All,
            Self::Repo => Self::Cwd,
            Self::All => Self::Repo,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Cwd => "Cwd",
            Self::Repo => "Repo",
            Self::All => "All",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ArchivedView {
    #[default]
    Active,
    Archived,
    All,
}

impl ArchivedView {
    pub(crate) fn toggled(self) -> Self {
        match self {
            Self::Active => Self::Archived,
            Self::Archived => Self::All,
            Self::All => Self::Active,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Archived => "Archived",
            Self::All => "All",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum SessionSort {
    #[default]
    Updated,
    Created,
}

impl SessionSort {
    pub(crate) fn toggled(self) -> Self {
        match self {
            Self::Updated => Self::Created,
            Self::Created => Self::Updated,
        }
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Updated => "Updated",
            Self::Created => "Created",
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct SessionsPickerOptions {
    pub scope: PickerScope,
    pub archived: ArchivedView,
    pub include_non_interactive: bool,
    pub fork_on_pick: bool,
    pub current_session_id: Option<String>,
    pub show_preview: bool,
}

impl Default for SessionsPickerOptions {
    fn default() -> Self {
        Self {
            scope: PickerScope::Cwd,
            archived: ArchivedView::Active,
            include_non_interactive: false,
            fork_on_pick: false,
            current_session_id: None,
            show_preview: true,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct PreviewEntry {
    pub role: String,
    pub text: String,
    pub is_error: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PickerSubMode {
    List,
    Rename {
        session_id: String,
        input: TextField,
    },
    ConfirmDelete {
        session_id: String,
        title: String,
    },
}

#[derive(Debug, Clone)]
pub(crate) enum SessionsPickerOutcome {
    Pending,
    Resume(SessionSummary),
    Fork(SessionSummary),
    Deleted(String),
    Renamed { id: String, title: String },
    Archived { id: String, archived: bool },
    Close,
}

#[derive(Debug, Clone)]
pub(crate) struct SessionsPicker {
    pub project_id: String,
    pub cwd: PathBuf,
    pub scope: PickerScope,
    pub archived: ArchivedView,
    pub sort: SessionSort,
    pub include_non_interactive: bool,
    pub fork_on_pick: bool,
    pub current_session_id: Option<String>,
    pub query: TextField,
    pub page: usize,
    pub selected: usize,
    pub sessions: Vec<SessionSummary>,
    pub has_next_page: bool,
    pub show_preview: bool,
    pub mode: PickerSubMode,
    /// `(message, is_error)` banner shown beneath the header.
    pub notice: Option<(String, bool)>,
    preview_for_id: Option<String>,
    preview_entries: Vec<PreviewEntry>,
}

impl SessionsPicker {
    pub(crate) fn open(
        db: &Db,
        project_id: impl Into<String>,
        cwd: PathBuf,
        opts: SessionsPickerOptions,
    ) -> Self {
        let mut picker = Self {
            project_id: project_id.into(),
            cwd,
            scope: opts.scope,
            archived: opts.archived,
            sort: SessionSort::Updated,
            include_non_interactive: opts.include_non_interactive,
            fork_on_pick: opts.fork_on_pick,
            current_session_id: opts.current_session_id,
            query: TextField::default(),
            page: 0,
            selected: 0,
            sessions: Vec::new(),
            has_next_page: false,
            show_preview: opts.show_preview,
            mode: PickerSubMode::List,
            notice: None,
            preview_for_id: None,
            preview_entries: Vec::new(),
        };
        picker.refresh(db);
        picker
    }

    pub(crate) fn selected_session(&self) -> Option<&SessionSummary> {
        if self.sessions.is_empty() {
            None
        } else {
            self.sessions
                .get(self.selected.min(self.sessions.len() - 1))
        }
    }

    #[cfg(test)]
    pub(crate) fn preview_entries(&self) -> &[PreviewEntry] {
        &self.preview_entries
    }

    #[cfg(test)]
    pub(crate) fn preview_session_id(&self) -> Option<&str> {
        self.preview_for_id.as_deref()
    }

    fn build_filter(&self) -> SessionListFilter {
        let scope = match self.scope {
            PickerScope::Cwd => SessionScope::Cwd(self.cwd.to_string_lossy().to_string()),
            PickerScope::Repo => SessionScope::Project(self.project_id.clone()),
            PickerScope::All => SessionScope::All,
        };
        let (include_archived, only_archived) = match self.archived {
            ArchivedView::Active => (false, false),
            ArchivedView::Archived => (true, true),
            ArchivedView::All => (true, false),
        };
        let search = {
            let trimmed = self.query.text.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        };
        SessionListFilter {
            scope,
            include_archived,
            only_archived,
            include_non_interactive: self.include_non_interactive,
            search,
            limit: PAGE_SIZE + 1,
            offset: self.page.saturating_mul(PAGE_SIZE),
        }
    }

    /// Re-query the database for the current scope, archive mode, sort, search, and page.
    pub(crate) fn refresh(&mut self, db: &Db) {
        let filter = self.build_filter();
        let order = match self.sort {
            SessionSort::Updated => freedas_db::SessionOrder::UpdatedDesc,
            SessionSort::Created => freedas_db::SessionOrder::CreatedDesc,
        };
        match db.query_sessions_ordered(&filter, order) {
            Ok(mut rows) => {
                self.has_next_page = rows.len() > PAGE_SIZE;
                rows.truncate(PAGE_SIZE);
                if rows.is_empty() && self.page > 0 {
                    // If the last row on a later page was deleted/archived, step back one page.
                    self.page -= 1;
                    let retry = self.build_filter();
                    if let Ok(mut prev_rows) = db.query_sessions_ordered(&retry, order) {
                        self.has_next_page = prev_rows.len() > PAGE_SIZE;
                        prev_rows.truncate(PAGE_SIZE);
                        rows = prev_rows;
                    }
                }
                self.sessions = rows;
                self.selected = self.selected.min(self.sessions.len().saturating_sub(1));
            }
            Err(e) => {
                self.sessions.clear();
                self.has_next_page = false;
                self.selected = 0;
                self.notice = Some((format!("query failed: {e}"), true));
            }
        }
        self.preview_for_id = None;
        self.sync_preview(db);
    }

    pub(crate) fn handle_paste(&mut self, raw: &str, db: &Db) {
        let cleaned = sanitize_text(raw).replace(['\r', '\n'], " ");
        if cleaned.is_empty() {
            return;
        }
        match &mut self.mode {
            PickerSubMode::List => {
                let prev = self.query.text.clone();
                self.query.insert_str(&cleaned);
                if self.query.text != prev {
                    self.page = 0;
                    self.selected = 0;
                    self.notice = None;
                    self.refresh(db);
                }
            }
            PickerSubMode::Rename { input, .. } => {
                input.insert_str(&cleaned);
            }
            PickerSubMode::ConfirmDelete { .. } => {}
        }
    }

    fn select_by_id(&mut self, id: &str) {
        if let Some(pos) = self.sessions.iter().position(|s| s.id == id) {
            self.selected = pos;
        }
    }

    /// Lazily load messages for the selected session when selection changes.
    pub(crate) fn sync_preview(&mut self, db: &Db) {
        if !self.show_preview {
            return;
        }
        let target_id = self.selected_session().map(|s| s.id.clone());
        if target_id == self.preview_for_id {
            return;
        }
        self.preview_for_id = target_id.clone();
        self.preview_entries.clear();
        let Some(sid) = target_id else {
            return;
        };
        let Ok(messages) = db.list_messages(&sid) else {
            return;
        };
        let start = messages.len().saturating_sub(PREVIEW_TAIL_MESSAGES);
        let tail = &messages[start..];
        let tail_ids: Vec<&str> = tail.iter().map(|m| m.id.as_str()).collect();
        let parts_by_msg = db
            .list_parts_for_message_ids(&sid, &tail_ids)
            .unwrap_or_default();
        for msg in tail {
            let mut text_blocks = Vec::new();
            let mut tool_names = Vec::new();
            for part in parts_by_msg.get(&msg.id).map(Vec::as_slice).unwrap_or(&[]) {
                if !matches!(part.kind.as_str(), "text" | "tool") {
                    continue;
                }
                let data: serde_json::Value =
                    serde_json::from_str(&part.data).unwrap_or(serde_json::Value::Null);
                match part.kind.as_str() {
                    "text" => {
                        if let Some(t) = data.get("text").and_then(|v| v.as_str())
                            && !t.trim().is_empty()
                        {
                            text_blocks.push(sanitize_text(t.trim()));
                        }
                    }
                    "tool" => {
                        if let Some(calls) = data.get("calls").and_then(|v| v.as_array()) {
                            for c in calls.iter().filter_map(|v| v.as_str()) {
                                tool_names.push(sanitize_text(c));
                            }
                        } else if let Some(name) = data.get("name").and_then(|v| v.as_str()) {
                            tool_names.push(sanitize_text(name));
                        }
                    }
                    _ => {}
                }
            }
            if let Some(err) = msg.error.as_deref().filter(|e| !e.trim().is_empty()) {
                self.preview_entries.push(PreviewEntry {
                    role: "error".into(),
                    text: sanitize_text(err.trim()),
                    is_error: true,
                });
                continue;
            }
            let combined = if !text_blocks.is_empty() {
                text_blocks.join("\n")
            } else if !tool_names.is_empty() {
                format!("[tools: {}]", tool_names.join(", "))
            } else {
                "(no text content)".to_string()
            };
            self.preview_entries.push(PreviewEntry {
                role: sanitize_text(&msg.role),
                text: combined,
                is_error: false,
            });
        }
    }

    pub(crate) fn move_selection(&mut self, delta: isize, db: &Db) {
        if delta < 0 {
            let step = (-delta) as usize;
            if self.selected >= step {
                self.selected -= step;
            } else if self.page > 0 {
                self.page -= 1;
                self.selected = PAGE_SIZE - 1;
                self.refresh(db);
                return;
            } else {
                self.selected = 0;
            }
        } else if delta > 0 {
            let step = delta as usize;
            let len = self.sessions.len();
            if len == 0 {
                return;
            }
            if self.selected + step < len {
                self.selected += step;
            } else if self.has_next_page {
                self.page += 1;
                self.selected = 0;
                self.refresh(db);
                return;
            } else {
                self.selected = len - 1;
            }
        }
        self.sync_preview(db);
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent, db: &Db) -> SessionsPickerOutcome {
        if key.kind == KeyEventKind::Release {
            return SessionsPickerOutcome::Pending;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        if ctrl && key.code == KeyCode::Char('c') {
            return SessionsPickerOutcome::Close;
        }

        match self.mode.clone() {
            PickerSubMode::Rename {
                session_id,
                mut input,
            } => match key.code {
                KeyCode::Esc => {
                    self.mode = PickerSubMode::List;
                    self.notice = None;
                    return SessionsPickerOutcome::Pending;
                }
                KeyCode::Enter => {
                    let trimmed = input.text.trim().to_string();
                    if trimmed.is_empty() {
                        self.notice = Some(("Title cannot be empty".into(), true));
                        self.mode = PickerSubMode::Rename { session_id, input };
                        return SessionsPickerOutcome::Pending;
                    }
                    match db.try_rename_session(&session_id, &trimmed) {
                        Ok(true) => {
                            self.mode = PickerSubMode::List;
                            self.refresh(db);
                            self.select_by_id(&session_id);
                            self.sync_preview(db);
                            self.notice = Some((format!("Renamed session to {trimmed}"), false));
                            return SessionsPickerOutcome::Renamed {
                                id: session_id,
                                title: trimmed,
                            };
                        }
                        Ok(false) => {
                            self.mode = PickerSubMode::List;
                            self.refresh(db);
                            self.notice = Some(("Session no longer exists".into(), true));
                            return SessionsPickerOutcome::Pending;
                        }
                        Err(e) => {
                            self.notice = Some((format!("Rename failed: {e}"), true));
                            self.mode = PickerSubMode::Rename { session_id, input };
                            return SessionsPickerOutcome::Pending;
                        }
                    }
                }
                _ => {
                    input.handle_key(key);
                    self.mode = PickerSubMode::Rename { session_id, input };
                    return SessionsPickerOutcome::Pending;
                }
            },
            PickerSubMode::ConfirmDelete { session_id, title } => match key.code {
                KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => {
                    self.mode = PickerSubMode::List;
                    self.notice = None;
                    return SessionsPickerOutcome::Pending;
                }
                KeyCode::Enter | KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.mode = PickerSubMode::List;
                    match db.delete_session(&session_id) {
                        Ok(true) => {
                            self.refresh(db);
                            self.notice = Some((format!("Deleted {title}"), false));
                            return SessionsPickerOutcome::Deleted(session_id);
                        }
                        Ok(false) => {
                            self.refresh(db);
                            self.notice = Some(("Session not found".into(), true));
                            return SessionsPickerOutcome::Pending;
                        }
                        Err(e) => {
                            self.notice = Some((format!("Delete failed: {e}"), true));
                            return SessionsPickerOutcome::Pending;
                        }
                    }
                }
                _ => return SessionsPickerOutcome::Pending,
            },
            PickerSubMode::List => {}
        }

        // List mode key handling.
        match key.code {
            KeyCode::Esc => return SessionsPickerOutcome::Close,
            KeyCode::Enter => {
                if let Some(session) = self.selected_session().cloned() {
                    return if self.fork_on_pick {
                        SessionsPickerOutcome::Fork(session)
                    } else {
                        SessionsPickerOutcome::Resume(session)
                    };
                }
            }
            KeyCode::Tab => {
                self.scope = self.scope.next();
                self.page = 0;
                self.selected = 0;
                self.notice = None;
                self.refresh(db);
            }
            KeyCode::BackTab => {
                self.scope = self.scope.prev();
                self.page = 0;
                self.selected = 0;
                self.notice = None;
                self.refresh(db);
            }
            KeyCode::Char('t') if ctrl => {
                self.show_preview = !self.show_preview;
                if self.show_preview {
                    self.preview_for_id = None;
                    self.sync_preview(db);
                }
            }
            KeyCode::Char('o') | KeyCode::Char('v') if ctrl => {
                self.archived = self.archived.toggled();
                self.page = 0;
                self.selected = 0;
                self.notice = None;
                self.refresh(db);
            }
            KeyCode::Char('s') | KeyCode::Char('S') if ctrl || alt => {
                self.sort = self.sort.toggled();
                self.page = 0;
                self.selected = 0;
                self.notice = None;
                self.refresh(db);
            }
            KeyCode::Char('f') | KeyCode::Char('F') if ctrl || alt => {
                if let Some(session) = self.selected_session().cloned() {
                    return SessionsPickerOutcome::Fork(session);
                }
            }
            KeyCode::F(2) => {
                self.begin_rename();
            }
            KeyCode::Char('r') | KeyCode::Char('R') if ctrl || alt => {
                self.begin_rename();
            }
            KeyCode::Char('a') | KeyCode::Char('A') if ctrl || alt => {
                if let Some(session) = self.selected_session().cloned() {
                    let target = !session.archived;
                    let res = if target {
                        db.archive_session(&session.id)
                    } else {
                        db.unarchive_session(&session.id)
                    };
                    match res {
                        Ok(true) => {
                            self.refresh(db);
                            self.notice = Some((
                                if target {
                                    "Archived session".to_string()
                                } else {
                                    "Unarchived session".to_string()
                                },
                                false,
                            ));
                            return SessionsPickerOutcome::Archived {
                                id: session.id,
                                archived: target,
                            };
                        }
                        Ok(false) => {
                            self.refresh(db);
                            self.notice = Some(("Session not found".into(), true));
                        }
                        Err(e) => {
                            self.notice = Some((format!("Archive update failed: {e}"), true));
                        }
                    }
                }
            }
            KeyCode::Delete => {
                self.begin_delete();
            }
            KeyCode::Char('d') | KeyCode::Char('D') if ctrl || alt => {
                self.begin_delete();
            }
            KeyCode::Up => self.move_selection(-1, db),
            KeyCode::Char('p') if ctrl => self.move_selection(-1, db),
            KeyCode::Down => self.move_selection(1, db),
            KeyCode::Char('n') if ctrl => self.move_selection(1, db),
            KeyCode::PageUp => {
                if self.page > 0 {
                    self.page -= 1;
                    self.selected = 0;
                    self.refresh(db);
                }
            }
            KeyCode::PageDown => {
                if self.has_next_page {
                    self.page += 1;
                    self.selected = 0;
                    self.refresh(db);
                }
            }
            KeyCode::Home if ctrl => {
                self.selected = 0;
                self.sync_preview(db);
            }
            KeyCode::End if ctrl => {
                self.selected = self.sessions.len().saturating_sub(1);
                self.sync_preview(db);
            }
            _ => {
                let prev = self.query.text.clone();
                if self.query.handle_key(key) && self.query.text != prev {
                    self.page = 0;
                    self.selected = 0;
                    self.notice = None;
                    self.refresh(db);
                }
            }
        }
        SessionsPickerOutcome::Pending
    }

    fn begin_rename(&mut self) {
        if let Some(session) = self.selected_session().cloned() {
            let initial = sanitize_text(&session.title).replace('\n', " ");
            self.mode = PickerSubMode::Rename {
                session_id: session.id,
                input: TextField::with_text(initial),
            };
            self.notice = None;
        }
    }

    fn begin_delete(&mut self) {
        if let Some(session) = self.selected_session().cloned() {
            let title = sanitize_text(&session.title);
            let display_title = if title.trim().is_empty() {
                session.id.clone()
            } else {
                truncate_display(&title, 48)
            };
            self.mode = PickerSubMode::ConfirmDelete {
                session_id: session.id,
                title: display_title,
            };
            self.notice = None;
        }
    }

    pub(crate) fn draw(&self, f: &mut Frame, area: Rect) {
        if area.width < 10 || area.height < 8 {
            return;
        }
        let width = ((area.width as usize * 92) / 100).clamp(10, 120) as u16;
        let height = if area.height <= 18 {
            area.height
        } else {
            ((area.height as usize * 86) / 100).clamp(8, 38) as u16
        };
        let rect = centered(area, width.min(area.width), height.min(area.height));

        let title = if self.fork_on_pick {
            " Sessions (Fork) "
        } else {
            " Sessions "
        };
        let block = Block::new()
            .borders(Borders::ALL)
            .title(title)
            .border_style(style::accent());
        let inner = block.inner(rect);

        f.render_widget(Clear, rect);
        f.render_widget(block, rect);
        if inner.height < 4 || inner.width < 6 {
            return;
        }

        let submode_h: u16 = match &self.mode {
            PickerSubMode::List => 0,
            PickerSubMode::Rename { .. } | PickerSubMode::ConfirmDelete { .. } => 2,
        };
        let footer_h: u16 = if inner.width >= 158 || inner.height <= 14 {
            1
        } else {
            2
        };

        let [header_area, meta_area, body_area, submode_area, footer_area] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(submode_h),
            Constraint::Length(footer_h),
        ])
        .areas(inner);

        self.draw_header(f, header_area);
        self.draw_meta(f, meta_area);

        if self.show_preview && body_area.width >= 70 {
            let [list_area, preview_area] =
                Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)])
                    .areas(body_area);
            self.draw_list(f, list_area);
            self.draw_preview(f, preview_area);
        } else {
            self.draw_list(f, body_area);
        }

        if submode_h > 0 {
            self.draw_submode(f, submode_area);
        }
        self.draw_footer(f, footer_area);
    }

    fn draw_header(&self, f: &mut Frame, area: Rect) {
        let mut scope_spans = Vec::new();
        for (i, s) in [PickerScope::Cwd, PickerScope::Repo, PickerScope::All]
            .into_iter()
            .enumerate()
        {
            if i > 0 {
                scope_spans.push(Span::styled(" ", style::dim()));
            }
            if s == self.scope {
                scope_spans.push(Span::styled(
                    format!("[{}]", s.label()),
                    style::accent().add_modifier(Modifier::BOLD),
                ));
            } else {
                scope_spans.push(Span::styled(s.label(), style::dim()));
            }
        }
        let arch_badge = format!(" [{}]", self.archived.label());
        let right_w: usize = scope_spans
            .iter()
            .map(|s| UnicodeWidthStr::width(s.content.as_ref()))
            .sum::<usize>()
            + UnicodeWidthStr::width(arch_badge.as_str())
            + 1;
        let right_u16 = (right_w as u16).min(area.width / 2);

        let [search_area, tabs_area] =
            Layout::horizontal([Constraint::Min(0), Constraint::Length(right_u16)]).areas(area);

        let avail = search_area.width.saturating_sub(3).max(1) as usize;
        let (before, after, cursor_col) = self.query.visible_parts(avail);
        let active_cursor = matches!(self.mode, PickerSubMode::List);
        let search_line = Line::from(vec![
            Span::styled("> ", style::accent()),
            Span::raw(before),
            Span::styled(if active_cursor { "▏" } else { "" }, style::accent()),
            Span::raw(after),
        ]);
        f.render_widget(Paragraph::new(search_line), search_area);
        if matches!(self.mode, PickerSubMode::List) {
            let cx = search_area
                .x
                .saturating_add(2 + cursor_col as u16)
                .min(search_area.x + search_area.width.saturating_sub(1));
            f.set_cursor_position((cx, search_area.y));
        }

        scope_spans.push(Span::styled(
            arch_badge,
            match self.archived {
                ArchivedView::Archived => style::warning().add_modifier(Modifier::BOLD),
                ArchivedView::All => style::accent().add_modifier(Modifier::BOLD),
                ArchivedView::Active => style::muted(),
            },
        ));
        f.render_widget(Paragraph::new(Line::from(scope_spans)), tabs_area);
    }

    fn draw_meta(&self, f: &mut Frame, area: Rect) {
        if let Some((msg, is_err)) = &self.notice {
            f.render_widget(
                Paragraph::new(truncate_display(&sanitize_text(msg), area.width as usize)).style(
                    if *is_err {
                        style::error()
                    } else {
                        style::success()
                    },
                ),
                area,
            );
            return;
        }
        let sort_label = self.sort.label();
        let cwd_text = center_truncate_path(
            &sanitize_text(&self.cwd.to_string_lossy()),
            (area.width as usize).saturating_sub(46).max(10),
        );
        let page_str = if self.has_next_page {
            format!("page {}+", self.page + 1)
        } else {
            format!("page {}", self.page + 1)
        };
        let pos_str = if self.sessions.is_empty() {
            "0/0".to_string()
        } else {
            format!(
                "{}/{}",
                self.selected.min(self.sessions.len() - 1) + 1,
                self.sessions.len()
            )
        };
        let text = format!("{pos_str} · {page_str} · sort: {sort_label} · dir: {cwd_text}");
        f.render_widget(
            Paragraph::new(truncate_display(&text, area.width as usize)).style(style::dim()),
            area,
        );
    }

    fn draw_list(&self, f: &mut Frame, area: Rect) {
        if area.height == 0 || area.width == 0 {
            return;
        }
        if self.sessions.is_empty() {
            let empty_msg = match self.archived {
                ArchivedView::Archived => "No archived sessions match this filter.",
                _ => "No matching sessions in this scope.",
            };
            let hint_msg = "Press Tab to widen scope (Cwd/Repo/All) or Ctrl+O for archived.";
            let lines = vec![
                Line::raw(""),
                Line::styled(
                    truncate_display(empty_msg, area.width as usize),
                    style::muted(),
                ),
                Line::styled(
                    truncate_display(hint_msg, area.width as usize),
                    style::dim(),
                ),
            ];
            f.render_widget(Paragraph::new(lines), area);
            return;
        }

        // Two lines per session when height allows, otherwise 1 line per session.
        let two_line = area.height >= 10;
        let rows_per_item = if two_line { 2 } else { 1 };
        let capacity = (area.height as usize / rows_per_item).max(1);
        let sel = self.selected.min(self.sessions.len() - 1);
        let offset = if self.sessions.len() <= capacity {
            0
        } else {
            sel.saturating_sub(capacity / 2)
                .min(self.sessions.len() - capacity)
        };

        let now_ms = freedas_core::paths::now_ms();
        let w = area.width as usize;
        let mut lines: Vec<Line<'static>> = Vec::with_capacity(capacity * rows_per_item);

        for (i, s) in self.sessions[offset..].iter().take(capacity).enumerate() {
            let is_sel = offset + i == sel;
            let is_cur = self.current_session_id.as_deref() == Some(s.id.as_str());
            let marker = if is_sel {
                "▸ "
            } else if is_cur {
                "* "
            } else {
                "  "
            };
            let fork_mark = if s.parent_id.is_some() { "↳ " } else { "" };
            let raw_title = sanitize_text(&s.title).replace('\n', " ");
            let title_text = if raw_title.trim().is_empty() {
                "(untitled)".to_string()
            } else {
                raw_title
            };
            let ts = match self.sort {
                SessionSort::Updated => s.updated_at,
                SessionSort::Created => s.created_at,
            };
            let time_str = format_relative_ms(ts, now_ms);
            let arch_tag = if s.archived { " [archived]" } else { "" };
            let cur_tag = if is_cur { " (current)" } else { "" };
            let meta_right = format!(
                " {time_str} · {} msg{}{arch_tag}{cur_tag}",
                s.message_count,
                if s.message_count == 1 { "" } else { "s" }
            );
            let title_budget = w
                .saturating_sub(UnicodeWidthStr::width(marker))
                .saturating_sub(UnicodeWidthStr::width(fork_mark))
                .saturating_sub(UnicodeWidthStr::width(meta_right.as_str()))
                .max(8);
            let line1_str = format!(
                "{marker}{fork_mark}{}{meta_right}",
                truncate_display(&title_text, title_budget)
            );
            let line1 = Line::from(vec![Span::styled(
                truncate_display(&line1_str, w),
                if is_sel {
                    style::selected().add_modifier(Modifier::BOLD)
                } else if is_cur {
                    style::accent().add_modifier(Modifier::BOLD)
                } else {
                    style::bold()
                },
            )]);
            lines.push(if is_sel {
                line1.style(style::selected())
            } else {
                line1
            });

            if two_line {
                let model = s
                    .model
                    .as_deref()
                    .map(sanitize_text)
                    .unwrap_or_else(|| sanitize_text(&s.agent));
                let snippet = s.preview.as_deref().map(sanitize_text).unwrap_or_else(|| {
                    center_truncate_path(&sanitize_text(&s.cwd), w.saturating_sub(24).max(10))
                });
                let branch = s
                    .git_branch
                    .as_deref()
                    .map(sanitize_text)
                    .filter(|b| !b.trim().is_empty());
                let detail = if let Some(b) = branch {
                    format!("  {} · {b} · {model} · {snippet}", short_id(&s.id))
                } else {
                    format!("  {} · {model} · {snippet}", short_id(&s.id))
                };
                let line2 = Line::styled(
                    truncate_display(&detail, w),
                    if is_sel {
                        style::selected()
                    } else {
                        style::dim()
                    },
                );
                lines.push(line2);
            }
        }
        f.render_widget(Paragraph::new(lines), area);
    }

    fn draw_preview(&self, f: &mut Frame, area: Rect) {
        let block = Block::new()
            .borders(Borders::LEFT)
            .title(" Preview ")
            .border_style(style::dim());
        let inner = block.inner(area);
        f.render_widget(block, area);
        if inner.height == 0 || inner.width < 4 {
            return;
        }

        let Some(session) = self.selected_session() else {
            f.render_widget(
                Paragraph::new("Select a session to preview.").style(style::dim()),
                inner,
            );
            return;
        };

        let w = inner.width as usize;
        let mut lines: Vec<Line<'static>> = Vec::new();
        let cwd_clean =
            center_truncate_path(&sanitize_text(&session.cwd), w.saturating_sub(5).max(8));
        lines.push(Line::styled(
            truncate_display(&format!("id: {}", session.id), w),
            style::dim(),
        ));
        lines.push(Line::styled(
            truncate_display(&format!("cwd: {cwd_clean}"), w),
            style::dim(),
        ));
        if let Some(branch) = session
            .git_branch
            .as_deref()
            .map(sanitize_text)
            .filter(|b| !b.trim().is_empty())
        {
            lines.push(Line::styled(
                truncate_display(&format!("branch: {branch}"), w),
                style::dim(),
            ));
        }
        if let Some(model) = &session.model {
            lines.push(Line::styled(
                truncate_display(&format!("model: {}", sanitize_text(model)), w),
                style::dim(),
            ));
        }
        lines.push(Line::raw(""));

        if self.preview_entries.is_empty() {
            if let Some(p) = &session.preview {
                for row in wrap_words(&sanitize_text(p), w) {
                    lines.push(Line::raw(row));
                }
            } else {
                lines.push(Line::styled("No messages recorded yet.", style::dim()));
            }
        } else {
            for entry in &self.preview_entries {
                let role_style = if entry.is_error {
                    style::error().add_modifier(Modifier::BOLD)
                } else if entry.role == "user" {
                    style::accent().add_modifier(Modifier::BOLD)
                } else {
                    style::bold()
                };
                let label = match entry.role.as_str() {
                    "user" => "You",
                    "assistant" => "Assistant",
                    other => other,
                };
                lines.push(Line::styled(format!("{label}:"), role_style));
                for row in wrap_words(&entry.text, w.saturating_sub(2).max(1)) {
                    lines.push(Line::styled(
                        format!("  {row}"),
                        if entry.is_error {
                            style::error()
                        } else {
                            ratatui::style::Style::default()
                        },
                    ));
                }
            }
        }

        let skip = lines.len().saturating_sub(inner.height as usize);
        let visible: Vec<Line> = lines.into_iter().skip(skip).collect();
        f.render_widget(Paragraph::new(visible), inner);
    }

    fn draw_submode(&self, f: &mut Frame, area: Rect) {
        let w = area.width as usize;
        match &self.mode {
            PickerSubMode::List => {}
            PickerSubMode::Rename { input, .. } => {
                let [top, bottom] =
                    Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);
                let prefix = "Rename: ";
                let avail = w.saturating_sub(prefix.len() + 2).max(1);
                let (before, after, col) = input.visible_parts(avail);
                f.render_widget(
                    Paragraph::new(Line::from(vec![
                        Span::styled(prefix, style::accent().add_modifier(Modifier::BOLD)),
                        Span::raw(before),
                        Span::styled("▏", style::accent()),
                        Span::raw(after),
                    ])),
                    top,
                );
                f.render_widget(
                    Paragraph::new(truncate_display("Enter save · Esc cancel", w))
                        .style(style::dim()),
                    bottom,
                );
                let cx = top
                    .x
                    .saturating_add(prefix.len() as u16 + col as u16)
                    .min(top.x + top.width.saturating_sub(1));
                f.set_cursor_position((cx, top.y));
            }
            PickerSubMode::ConfirmDelete { title, .. } => {
                let [top, bottom] =
                    Layout::vertical([Constraint::Length(1), Constraint::Length(1)]).areas(area);
                f.render_widget(
                    Paragraph::new(truncate_display(
                        &format!("Delete session \"{title}\"? This cannot be undone."),
                        w,
                    ))
                    .style(style::error().add_modifier(Modifier::BOLD)),
                    top,
                );
                f.render_widget(
                    Paragraph::new(truncate_display("y/Enter confirm delete · n/Esc cancel", w))
                        .style(style::warning()),
                    bottom,
                );
            }
        }
    }

    fn draw_footer(&self, f: &mut Frame, area: Rect) {
        let primary = if self.fork_on_pick { "fork" } else { "resume" };
        let line1 = format!(
            "Enter {primary} · Alt+F/Ctrl+F fork · Alt+R/F2 rename · Alt+A/Ctrl+A archive · Alt+D/Del delete"
        );
        let line2 = "Tab scope · Ctrl+O archived · Ctrl+S sort · Ctrl+T preview · PgUp/PgDn page · Esc close";
        if area.height >= 2 {
            f.render_widget(
                Paragraph::new(vec![
                    Line::styled(truncate_display(&line1, area.width as usize), style::dim()),
                    Line::styled(truncate_display(line2, area.width as usize), style::dim()),
                ]),
                area,
            );
        } else {
            f.render_widget(
                Paragraph::new(truncate_display(
                    &format!("{line1} · {line2}"),
                    area.width as usize,
                ))
                .style(style::dim()),
                area,
            );
        }
    }
}

fn short_id(id: &str) -> String {
    let chars: Vec<char> = id.chars().collect();
    if chars.len() <= 12 {
        id.to_string()
    } else {
        let tail: String = chars[chars.len() - 8..].iter().collect();
        format!("…{tail}")
    }
}

fn format_relative_ms(ts_ms: i64, now_ms: i64) -> String {
    if ts_ms <= 0 {
        return "unknown".into();
    }
    let diff_secs = (now_ms - ts_ms).max(0) / 1000;
    if diff_secs < 60 {
        "just now".into()
    } else if diff_secs < 3_600 {
        format!("{}m ago", diff_secs / 60)
    } else if diff_secs < 86_400 {
        format!("{}h ago", diff_secs / 3_600)
    } else if diff_secs < 7 * 86_400 {
        format!("{}d ago", diff_secs / 86_400)
    } else {
        let fmt = time::macros::format_description!("[year]-[month]-[day]");
        time::OffsetDateTime::from_unix_timestamp(ts_ms / 1000)
            .ok()
            .and_then(|d| d.format(&fmt).ok())
            .unwrap_or_else(|| format!("{}d ago", diff_secs / 86_400))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn temp_db(tag: &str) -> (Db, PathBuf) {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "freedas-sesspicker-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = Db::open(&dir.join("test.db")).unwrap();
        (db, dir)
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn ctrl(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL)
    }

    fn alt(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT)
    }

    fn render_picker(picker: &SessionsPicker, width: u16, height: u16) -> String {
        let mut term = Terminal::new(TestBackend::new(width, height)).unwrap();
        term.draw(|f| picker.draw(f, f.area())).unwrap();
        term.backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect()
    }

    #[test]
    fn scope_cycling_and_archive_toggle_and_search_work() {
        let (db, dir) = temp_db("scope");
        let p1 = dir.join("proj1");
        let sub1 = p1.join("sub");
        let p2 = dir.join("proj2");
        std::fs::create_dir_all(&sub1).unwrap();
        std::fs::create_dir_all(&p2).unwrap();

        let pid1 = db.ensure_project(&p1).unwrap();
        let pid2 = db.ensure_project(&p2).unwrap();

        let s_cwd = db
            .create_session_with(
                &pid1,
                "build",
                "Alpha work",
                None,
                Some(&sub1.to_string_lossy()),
                true,
            )
            .unwrap();
        let s_repo = db
            .create_session_with(
                &pid1,
                "build",
                "Repo sibling",
                None,
                Some(&p1.to_string_lossy()),
                true,
            )
            .unwrap();
        let s_other = db
            .create_session_with(
                &pid2,
                "plan",
                "Other project",
                None,
                Some(&p2.to_string_lossy()),
                true,
            )
            .unwrap();

        let mut picker =
            SessionsPicker::open(&db, &pid1, sub1.clone(), SessionsPickerOptions::default());
        assert_eq!(picker.scope, PickerScope::Cwd);
        assert_eq!(picker.sessions.len(), 1);
        assert_eq!(picker.sessions[0].id, s_cwd);

        // Tab -> Repo
        picker.handle_key(key(KeyCode::Tab), &db);
        assert_eq!(picker.scope, PickerScope::Repo);
        assert_eq!(picker.sessions.len(), 2);
        assert!(picker.sessions.iter().any(|s| s.id == s_repo));

        // Tab -> All
        picker.handle_key(key(KeyCode::Tab), &db);
        assert_eq!(picker.scope, PickerScope::All);
        assert_eq!(picker.sessions.len(), 3);
        assert!(picker.sessions.iter().any(|s| s.id == s_other));

        // Filter as you type.
        for c in "Other".chars() {
            picker.handle_key(key(KeyCode::Char(c)), &db);
        }
        assert_eq!(picker.sessions.len(), 1);
        assert_eq!(picker.sessions[0].id, s_other);

        // Ctrl+U clears filter.
        picker.handle_key(ctrl('u'), &db);
        assert_eq!(picker.sessions.len(), 3);

        // Archive selected session with Alt+A, then view archived with Ctrl+O.
        let target_id = picker.selected_session().unwrap().id.clone();
        let res = picker.handle_key(alt('a'), &db);
        assert!(matches!(
            res,
            SessionsPickerOutcome::Archived { ref id, archived: true } if id == &target_id
        ));
        assert_eq!(picker.sessions.len(), 2);

        picker.handle_key(ctrl('o'), &db);
        assert_eq!(picker.archived, ArchivedView::Archived);
        assert_eq!(picker.sessions.len(), 1);
        assert_eq!(picker.sessions[0].id, target_id);

        // Second Ctrl+O reaches ArchivedView::All; third returns to Active.
        picker.handle_key(ctrl('o'), &db);
        assert_eq!(picker.archived, ArchivedView::All);
        assert_eq!(picker.sessions.len(), 3);
        picker.handle_key(ctrl('o'), &db);
        assert_eq!(picker.archived, ArchivedView::Active);
        assert_eq!(picker.sessions.len(), 2);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn inline_rename_delete_confirm_and_lazy_preview_work() {
        let (db, dir) = temp_db("actions");
        let pid = db.ensure_project(&dir).unwrap();
        let sid1 = db
            .create_session_with(
                &pid,
                "build",
                "First title",
                None,
                Some(&dir.to_string_lossy()),
                true,
            )
            .unwrap();
        let sid2 = db
            .create_session_with(
                &pid,
                "build",
                "Second title",
                None,
                Some(&dir.to_string_lossy()),
                true,
            )
            .unwrap();

        let m1 = db
            .add_message(&sid1, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid1,
            &m1,
            0,
            "text",
            &serde_json::json!({"text": "Hello from session one"}),
        )
        .unwrap();
        let m2 = db
            .add_message(&sid2, "assistant", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid2,
            &m2,
            0,
            "text",
            &serde_json::json!({"text": "Reply in session two"}),
        )
        .unwrap();

        let mut picker = SessionsPicker::open(
            &db,
            &pid,
            dir.clone(),
            SessionsPickerOptions {
                scope: PickerScope::Repo,
                ..Default::default()
            },
        );
        // Lazy preview loaded for initial selection.
        let rendered = render_picker(&picker, 100, 26);
        assert!(rendered.contains("Sessions"), "{rendered}");
        assert!(rendered.contains("Preview"), "{rendered}");

        // Move selection down and confirm preview updates lazily.
        let initial_preview_id = picker.preview_session_id().unwrap().to_string();
        picker.handle_key(key(KeyCode::Down), &db);
        let second_preview_id = picker.preview_session_id().unwrap().to_string();
        assert_ne!(initial_preview_id, second_preview_id);
        assert!(!picker.preview_entries().is_empty());

        // Inline rename with Alt+R.
        picker.handle_key(alt('r'), &db);
        assert!(matches!(picker.mode, PickerSubMode::Rename { .. }));
        picker.handle_key(ctrl('u'), &db);
        for c in "Renamed cleanly".chars() {
            picker.handle_key(key(KeyCode::Char(c)), &db);
        }
        let renamed = picker.handle_key(key(KeyCode::Enter), &db);
        assert!(matches!(
            renamed,
            SessionsPickerOutcome::Renamed { ref title, .. } if title == "Renamed cleanly"
        ));
        assert_eq!(picker.selected_session().unwrap().title, "Renamed cleanly");

        // Delete with confirmation (Alt+D then 'y').
        let del_id = picker.selected_session().unwrap().id.clone();
        picker.handle_key(alt('d'), &db);
        assert!(matches!(picker.mode, PickerSubMode::ConfirmDelete { .. }));
        let confirm_view = render_picker(&picker, 100, 26);
        assert!(confirm_view.contains("Delete session"), "{confirm_view}");

        let deleted = picker.handle_key(key(KeyCode::Char('y')), &db);
        assert!(matches!(deleted, SessionsPickerOutcome::Deleted(ref id) if id == &del_id));
        assert_eq!(picker.sessions.len(), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn pagination_pages_by_twenty_five() {
        let (db, dir) = temp_db("paging");
        let pid = db.ensure_project(&dir).unwrap();
        for i in 0..30 {
            db.create_session_with(
                &pid,
                "build",
                &format!("Session {i:02}"),
                None,
                Some(&dir.to_string_lossy()),
                true,
            )
            .unwrap();
        }
        let mut picker =
            SessionsPicker::open(&db, &pid, dir.clone(), SessionsPickerOptions::default());
        assert_eq!(picker.sessions.len(), PAGE_SIZE);
        assert!(picker.has_next_page);

        picker.handle_key(key(KeyCode::PageDown), &db);
        assert_eq!(picker.page, 1);
        assert_eq!(picker.sessions.len(), 5);
        assert!(!picker.has_next_page);

        picker.handle_key(key(KeyCode::PageUp), &db);
        assert_eq!(picker.page, 0);
        assert_eq!(picker.sessions.len(), PAGE_SIZE);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn fork_shortcut_preview_toggle_and_tiny_render_work() {
        let (db, dir) = temp_db("fork-preview");
        let pid = db.ensure_project(&dir).unwrap();
        let sid = db
            .create_session_with(
                &pid,
                "build",
                "Work session",
                None,
                Some(&dir.to_string_lossy()),
                true,
            )
            .unwrap();

        let mut picker =
            SessionsPicker::open(&db, &pid, dir.clone(), SessionsPickerOptions::default());
        assert!(picker.show_preview);
        picker.handle_key(ctrl('t'), &db);
        assert!(!picker.show_preview);
        picker.handle_key(ctrl('t'), &db);
        assert!(picker.show_preview);

        // Rendering on tiny 4x2 terminal must not panic.
        let _ = render_picker(&picker, 4, 2);

        // Alt+F triggers Fork outcome.
        let out = picker.handle_key(alt('f'), &db);
        assert!(matches!(out, SessionsPickerOutcome::Fork(ref s) if s.id == sid));

        // Esc in Rename cancels without renaming; Esc in List closes.
        picker.handle_key(alt('r'), &db);
        assert!(matches!(picker.mode, PickerSubMode::Rename { .. }));
        picker.handle_key(key(KeyCode::Esc), &db);
        assert!(matches!(picker.mode, PickerSubMode::List));
        let closed = picker.handle_key(key(KeyCode::Esc), &db);
        assert!(matches!(closed, SessionsPickerOutcome::Close));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn preview_wraps_on_word_boundaries() {
        let (db, dir) = temp_db("preview-wrap");
        let pid = db.ensure_project(&dir).unwrap();
        let sid = db
            .create_session_with(
                &pid,
                "build",
                "Long preview",
                None,
                Some(&dir.to_string_lossy()),
                true,
            )
            .unwrap();
        let mid = db
            .add_message(&sid, "user", &serde_json::json!({}))
            .unwrap();
        db.add_part(
            &sid,
            &mid,
            0,
            "text",
            &serde_json::json!({"text": "Check files inside untrusted repositories carefully"}),
        )
        .unwrap();

        let picker = SessionsPicker::open(&db, &pid, dir.clone(), SessionsPickerOptions::default());
        let mut term = Terminal::new(TestBackend::new(80, 20)).unwrap();
        term.draw(|f| picker.draw(f, f.area())).unwrap();
        let buf = term.backend().buffer();
        let rendered_rows: Vec<String> = (0..20)
            .map(|y| (0..80).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect();
        let joined = rendered_rows.join("\n");
        assert!(joined.contains("untrusted"), "{joined}");
        assert!(joined.contains("repositories"), "{joined}");
        assert!(joined.contains("carefully"), "{joined}");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn inline_fourteen_row_height_shows_multiple_sessions() {
        let (db, dir) = temp_db("inline-14");
        let pid = db.ensure_project(&dir).unwrap();
        for i in 0..6 {
            db.create_session_with(
                &pid,
                "build",
                &format!("Inline Session {i}"),
                None,
                Some(&dir.to_string_lossy()),
                true,
            )
            .unwrap();
        }
        let picker = SessionsPicker::open(
            &db,
            &pid,
            dir.clone(),
            SessionsPickerOptions {
                scope: PickerScope::Repo,
                ..Default::default()
            },
        );
        let rendered = render_picker(&picker, 120, 14);
        let visible_count = (0..6)
            .filter(|i| rendered.contains(&format!("Inline Session {i}")))
            .count();
        assert!(
            visible_count >= 5,
            "expected multiple compact session rows in 14-row inline area, got {visible_count}: {rendered}"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ctrl_c_closes_sessions_picker() {
        let (db, dir) = temp_db("ctrl-c-close");
        let pid = db.ensure_project(&dir).unwrap();
        let mut picker =
            SessionsPicker::open(&db, &pid, dir.clone(), SessionsPickerOptions::default());
        let outcome = picker.handle_key(
            KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL),
            &db,
        );
        assert!(matches!(outcome, SessionsPickerOutcome::Close));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn renders_git_branch_sort_toggle_and_paste_in_sessions_picker() {
        let (db, dir) = temp_db("branch-sort-paste");
        let pid = db.ensure_project(&dir).unwrap();
        let s_old = db
            .create_session_with(
                &pid,
                "build",
                "Alpha session",
                None,
                Some(&dir.to_string_lossy()),
                true,
            )
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(15));
        let s_new = db
            .create_session_with(
                &pid,
                "build",
                "Beta session",
                None,
                Some(&dir.to_string_lossy()),
                true,
            )
            .unwrap();
        db.set_session_git_branch(&s_old, "feat/wave9c").unwrap();
        db.set_session_git_branch(&s_new, "main").unwrap();
        db.set_session_model(&s_new, "anthropic", "claude-sonnet-4-5", None)
            .unwrap();
        // Touch s_old so its updated_at becomes newer than s_new, while created_at stays older.
        std::thread::sleep(std::time::Duration::from_millis(15));
        db.rename_session(&s_old, "Alpha session").unwrap();

        let mut picker = SessionsPicker::open(
            &db,
            &pid,
            dir.clone(),
            SessionsPickerOptions {
                scope: PickerScope::Repo,
                ..Default::default()
            },
        );
        assert_eq!(picker.sort, SessionSort::Updated);
        assert_eq!(picker.sessions[0].id, s_old);
        let rendered = render_picker(&picker, 120, 26);
        assert!(rendered.contains("feat/wave9c"), "{rendered}");
        assert!(rendered.contains("sort: Updated"), "{rendered}");

        // Toggle sort with Ctrl+S -> Created puts s_new first.
        picker.handle_key(ctrl('s'), &db);
        assert_eq!(picker.sort, SessionSort::Created);
        assert_eq!(picker.sessions[0].id, s_new);
        let rendered_created = render_picker(&picker, 120, 26);
        assert!(
            rendered_created.contains("sort: Created"),
            "{rendered_created}"
        );

        // Paste filters list in List mode and edits title in Rename mode.
        picker.handle_paste("Alpha\n", &db);
        assert_eq!(picker.sessions.len(), 1);
        assert_eq!(picker.sessions[0].id, s_old);

        // Search matches git branch and model provider cleanly.
        picker.handle_key(ctrl('u'), &db);
        picker.handle_paste("feat/wave9c", &db);
        assert_eq!(picker.sessions.len(), 1);
        assert_eq!(picker.sessions[0].id, s_old);

        picker.handle_key(ctrl('u'), &db);
        picker.handle_paste("anthropic", &db);
        assert_eq!(picker.sessions.len(), 1);
        assert_eq!(picker.sessions[0].id, s_new);

        picker.handle_key(ctrl('u'), &db);
        picker.handle_key(alt('r'), &db);
        picker.handle_key(ctrl('u'), &db);
        picker.handle_paste("Pasted\nTitle", &db);
        let renamed = picker.handle_key(key(KeyCode::Enter), &db);
        assert!(matches!(
            renamed,
            SessionsPickerOutcome::Renamed { ref title, .. } if title == "Pasted Title"
        ));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn created_sort_paginates_across_pages_and_steps_back_when_emptied() {
        let (db, dir) = temp_db("created-paging");
        let pid = db.ensure_project(&dir).unwrap();
        let mut ids = Vec::new();
        for i in 0..27 {
            std::thread::sleep(std::time::Duration::from_millis(2));
            ids.push(
                db.create_session_with(
                    &pid,
                    "build",
                    &format!("Created {i:02}"),
                    None,
                    Some(&dir.to_string_lossy()),
                    true,
                )
                .unwrap(),
            );
        }
        // Touch oldest so Updated order puts it on page 0 while Created order keeps it on page 1.
        std::thread::sleep(std::time::Duration::from_millis(5));
        db.rename_session(&ids[0], "Oldest Renamed").unwrap();

        let mut picker = SessionsPicker::open(
            &db,
            &pid,
            dir.clone(),
            SessionsPickerOptions {
                scope: PickerScope::Repo,
                ..Default::default()
            },
        );
        picker.handle_key(ctrl('s'), &db);
        assert_eq!(picker.sort, SessionSort::Created);
        assert_eq!(picker.sessions.len(), PAGE_SIZE);
        assert!(picker.has_next_page);
        assert_eq!(picker.sessions[0].id, ids[26]);

        picker.handle_key(key(KeyCode::PageDown), &db);
        assert_eq!(picker.page, 1);
        assert!(!picker.has_next_page);
        assert_eq!(
            picker
                .sessions
                .iter()
                .map(|s| s.id.as_str())
                .collect::<Vec<_>>(),
            vec![ids[1].as_str(), ids[0].as_str()]
        );

        // Removing the remaining rows on page 1 steps cleanly back to page 0.
        db.delete_session(&ids[0]).unwrap();
        db.delete_session(&ids[1]).unwrap();
        picker.refresh(&db);
        assert_eq!(picker.page, 0);
        assert_eq!(picker.sessions.len(), PAGE_SIZE);
        assert!(!picker.has_next_page);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sync_preview_loads_only_tail_messages_and_skips_non_preview_part_kinds() {
        let (db, dir) = temp_db("preview_tail");
        let proj = dir.join("proj");
        std::fs::create_dir_all(&proj).unwrap();
        let pid = db.ensure_project(&proj).unwrap();
        let sid = db
            .create_session(&pid, "build", "long session", None)
            .unwrap();

        for i in 0..(PREVIEW_TAIL_MESSAGES + 4) {
            let role = if i % 2 == 0 { "user" } else { "assistant" };
            let mid = db.add_message(&sid, role, &serde_json::json!({})).unwrap();
            db.add_part(
                &sid,
                &mid,
                0,
                "text",
                &serde_json::json!({"text": format!("msg-{i:02}")}),
            )
            .unwrap();
            db.add_part(
                &sid,
                &mid,
                1,
                "tool_result",
                &serde_json::json!({"output": "ignored"}),
            )
            .unwrap();
        }

        let mut picker = SessionsPicker::open(
            &db,
            &pid,
            proj,
            SessionsPickerOptions {
                scope: PickerScope::Repo,
                ..Default::default()
            },
        );
        picker.show_preview = true;
        picker.sync_preview(&db);

        assert_eq!(picker.preview_entries.len(), PREVIEW_TAIL_MESSAGES);
        let texts: Vec<&str> = picker
            .preview_entries
            .iter()
            .map(|e| e.text.as_str())
            .collect();
        assert!(
            !texts.contains(&"msg-00"),
            "old turn outside tail window: {texts:?}"
        );
        assert!(texts.contains(&"msg-04"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
