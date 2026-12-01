//! Startup directory trust prompt, resume CWD mismatch chooser, and `/login` picker.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use freedas_core::config::{Config, is_project_trust_decided, set_project_trusted};
use freedas_core::paths::Paths;
use freedas_provider::{
    ActiveAuthStatus, LoginMethodInfo, LoginMethodKind, ProviderAuthStatus, active_auth_status,
    known_provider_ids, provider_login_method_summary, provider_login_methods,
};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};
use unicode_width::UnicodeWidthStr;

use crate::approval::{TextField, sanitize_text, truncate_display};
use crate::composer::wrap_words;
use crate::style;
use crate::view::centered;

const TRUST_DOC_FILES: &[&str] = &["AGENTS.override.md", "AGENTS.md", "CLAUDE.md", "CONTEXT.md"];

/// Truncate a filesystem path from the middle, preserving leading and trailing segments.
pub(crate) fn center_truncate_path(path: &str, max_width: usize) -> String {
    if max_width == 0 {
        return String::new();
    }
    if UnicodeWidthStr::width(path) <= max_width {
        return path.to_string();
    }
    if max_width == 1 {
        return "…".to_string();
    }
    let sep = std::path::MAIN_SEPARATOR;
    let leading_sep = path.starts_with(sep);
    let raw: Vec<&str> = path.split(sep).filter(|s| !s.is_empty()).collect();
    if raw.len() <= 2 {
        return front_truncate(path, max_width);
    }

    let join_parts = |left: usize, right: usize| -> String {
        let mut out = String::new();
        if leading_sep {
            out.push(sep);
        }
        for (i, seg) in raw[..left].iter().enumerate() {
            if i > 0 {
                out.push(sep);
            }
            out.push_str(seg);
        }
        if !out.is_empty() && !out.ends_with(sep) {
            out.push(sep);
        }
        out.push('…');
        for seg in &raw[raw.len() - right..] {
            out.push(sep);
            out.push_str(seg);
        }
        out
    };

    // Prefer keeping the anchor prefix plus at least the final 1-2 segments.
    for right in (1..=raw.len().saturating_sub(1)).rev() {
        for left in (1..=raw.len().saturating_sub(right)).rev() {
            let candidate = join_parts(left, right);
            if UnicodeWidthStr::width(candidate.as_str()) <= max_width {
                return candidate;
            }
        }
    }
    front_truncate(path, max_width)
}

fn front_truncate(s: &str, max_width: usize) -> String {
    if max_width == 0 {
        return String::new();
    }
    if UnicodeWidthStr::width(s) <= max_width {
        return s.to_string();
    }
    if max_width == 1 {
        return "…".to_string();
    }
    let mut kept = Vec::new();
    let mut used = 1usize;
    for ch in s.chars().rev() {
        let w = unicode_width::UnicodeWidthChar::width(ch)
            .unwrap_or(1)
            .max(1);
        if used + w > max_width {
            break;
        }
        used += w;
        kept.push(ch);
    }
    kept.reverse();
    let mut out = String::from("…");
    for ch in kept {
        out.push(ch);
    }
    out
}

fn safe_plain_filename(name: &str) -> bool {
    !name.is_empty() && !name.contains('/') && !name.contains('\\') && name != "." && name != ".."
}

/// Nearest ancestor of `cwd` (inclusive) containing `.git` or any configured project marker.
pub(crate) fn find_git_or_project_root(cwd: &Path, markers: &[String]) -> Option<PathBuf> {
    let mut clean: Vec<&str> = markers
        .iter()
        .map(|m| m.trim())
        .filter(|m| safe_plain_filename(m))
        .collect();
    if !clean.contains(&".git") {
        clean.push(".git");
    }
    let start = cwd.canonicalize().unwrap_or_else(|_| cwd.to_path_buf());
    start
        .ancestors()
        .find(|dir| {
            clean
                .iter()
                .any(|m| std::fs::symlink_metadata(dir.join(m)).is_ok())
        })
        .map(Path::to_path_buf)
}

fn config_file_mcp_names(path: &Path) -> BTreeSet<String> {
    let Ok(raw) = freedas_core::read_capped_utf8(path, 4 * 1024 * 1024, true) else {
        return BTreeSet::new();
    };
    let Ok(val) = freedas_core::config::parse_jsonc_value(&raw) else {
        return BTreeSet::new();
    };
    val.get("mcp")
        .and_then(|v| v.as_object())
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default()
}

fn dir_has_trust_trigger(dir: &Path, home: &Path, fallback_docs: &[String]) -> bool {
    let is_home = dir == home
        || (dir.canonicalize().ok().is_some()
            && dir.canonicalize().ok() == home.canonicalize().ok());

    // `$HOME/.freedas/bin` holds user binaries, so ignore `$HOME/.freedas` unless it holds a project config.
    let dot_freedas = dir.join(".freedas");
    if dot_freedas.is_dir()
        && (!is_home
            || dot_freedas.join("freedas.json").is_file()
            || dot_freedas.join("freedas.jsonc").is_file())
    {
        return true;
    }

    for name in TRUST_DOC_FILES {
        if dir.join(name).is_file() {
            return true;
        }
    }
    for extra in fallback_docs {
        let trimmed = extra.trim();
        if safe_plain_filename(trimmed) && dir.join(trimmed).is_file() {
            return true;
        }
    }

    for cfg_path in [
        dir.join("freedas.json"),
        dir.join("freedas.jsonc"),
        dot_freedas.join("freedas.json"),
        dot_freedas.join("freedas.jsonc"),
    ] {
        if !config_file_mcp_names(&cfg_path).is_empty() {
            return true;
        }
    }

    false
}

/// True only when project trust has not been decided yet AND the directory (or enclosing
/// git/project root) contains `.freedas/`, project MCP servers, or instruction docs
/// (`AGENTS.md`, `AGENTS.override.md`, `CLAUDE.md`, `CONTEXT.md`).
pub(crate) fn should_prompt_trust(paths: &Paths, cfg: &Config) -> bool {
    if cfg.trust_project_code {
        return false;
    }
    let cwd = paths
        .project_root
        .canonicalize()
        .unwrap_or_else(|_| paths.project_root.clone());
    let root = find_git_or_project_root(&cwd, &cfg.project_root_markers);
    let trust_target = root.clone().unwrap_or_else(|| cwd.clone());

    if is_project_trust_decided(paths, &paths.project_root)
        || is_project_trust_decided(paths, &trust_target)
    {
        return false;
    }

    let mut dirs: Vec<PathBuf> = if let Some(r) = &root {
        cwd.ancestors()
            .take_while(|d| d.starts_with(r))
            .map(Path::to_path_buf)
            .collect()
    } else {
        vec![cwd.clone()]
    };
    dirs.reverse();

    if dirs
        .iter()
        .any(|d| dir_has_trust_trigger(d, &paths.home, &cfg.project_doc_fallback_filenames))
    {
        return true;
    }

    // Also catch in-memory or non-standard project MCP entries not defined in global config.
    if !cfg.mcp.is_empty() {
        let mut global_mcps = config_file_mcp_names(&paths.global_config());
        global_mcps.extend(config_file_mcp_names(
            &paths.config_dir.join("freedas.jsonc"),
        ));
        if cfg.mcp.keys().any(|k| !global_mcps.contains(k)) {
            return true;
        }
    }

    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrustChoice {
    Trust,
    Untrusted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TrustOutcome {
    Trusted,
    Untrusted,
    UntrustedSessionOnly,
}

#[derive(Debug, Clone)]
pub(crate) struct TrustPromptState {
    pub cwd: PathBuf,
    pub trust_target: PathBuf,
    pub selected: TrustChoice,
    pub error: Option<String>,
}

impl TrustPromptState {
    pub(crate) fn new(paths: &Paths, cfg: &Config) -> Self {
        let cwd = paths
            .project_root
            .canonicalize()
            .unwrap_or_else(|_| paths.project_root.clone());
        let trust_target = find_git_or_project_root(&cwd, &cfg.project_root_markers)
            .unwrap_or_else(|| cwd.clone());
        Self {
            cwd,
            trust_target,
            selected: TrustChoice::Trust,
            error: None,
        }
    }

    /// Handle one key event. Requires explicit `Enter` to persist a trust decision;
    /// single-digit `1` only moves highlight and never auto-trusts.
    pub(crate) fn handle_key(&mut self, key: KeyEvent, paths: &Paths) -> Option<TrustOutcome> {
        if key.kind == KeyEventKind::Release {
            return None;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            code if is_modal_nav_up(code, ctrl, alt) => {
                self.selected = TrustChoice::Trust;
                self.error = None;
            }
            code if is_modal_nav_down(code, ctrl, alt) => {
                self.selected = TrustChoice::Untrusted;
                self.error = None;
            }
            KeyCode::Tab | KeyCode::BackTab => {
                self.selected = match self.selected {
                    TrustChoice::Trust => TrustChoice::Untrusted,
                    TrustChoice::Untrusted => TrustChoice::Trust,
                };
                self.error = None;
            }
            KeyCode::Char('1') if !ctrl && !alt => {
                self.selected = TrustChoice::Trust;
                self.error = None;
            }
            KeyCode::Char('2') if !ctrl && !alt => {
                self.selected = TrustChoice::Untrusted;
                self.error = None;
            }
            KeyCode::Esc => {
                return Some(TrustOutcome::UntrustedSessionOnly);
            }
            KeyCode::Enter => {
                let trusted = self.selected == TrustChoice::Trust;
                match set_project_trusted(paths, &self.trust_target, trusted) {
                    Ok(()) => {
                        self.error = None;
                        return Some(if trusted {
                            TrustOutcome::Trusted
                        } else {
                            TrustOutcome::Untrusted
                        });
                    }
                    Err(e) => {
                        self.error = Some(format!("failed to save trust setting: {e}"));
                    }
                }
            }
            _ => {}
        }
        None
    }

    pub(crate) fn draw(&self, f: &mut Frame, area: Rect) {
        if area.width < 6 || area.height < 6 {
            return;
        }
        let width = 78u16.min(area.width);
        let content_w = width.saturating_sub(4).max(1) as usize;

        let cwd_str = sanitize_text(&self.cwd.display().to_string());
        let target_str = sanitize_text(&self.trust_target.display().to_string());

        let mut lines: Vec<Line<'static>> = Vec::new();
        lines.push(Line::styled("Directory:", style::dim()));
        lines.push(Line::styled(
            center_truncate_path(&cwd_str, content_w),
            style::accent().add_modifier(Modifier::BOLD),
        ));

        if self.cwd != self.trust_target {
            lines.push(Line::raw(""));
            for row in wrap_words(
                "Note: this directory is inside a repository; trust applies to the repository root:",
                content_w,
            ) {
                lines.push(Line::styled(row, style::warning()));
            }
            lines.push(Line::styled(
                center_truncate_path(&target_str, content_w),
                style::warning().add_modifier(Modifier::BOLD),
            ));
        }

        lines.push(Line::raw(""));
        for row in wrap_words(
            "Project config (.freedas/), project MCP servers, hooks, and instruction files in this directory can configure tools or execute local commands. Trust this directory only if you created or reviewed these files.",
            content_w,
        ) {
            lines.push(Line::raw(row));
        }

        lines.push(Line::raw(""));
        let options = [
            (
                TrustChoice::Trust,
                "1. Trust this directory",
                "Load project config, instructions, skills, and project MCP servers",
            ),
            (
                TrustChoice::Untrusted,
                "2. Use read-only (untrusted) mode",
                "Ignore project executable settings and mark repo instructions untrusted",
            ),
        ];
        for (choice, label, detail) in options {
            let is_sel = self.selected == choice;
            let marker = if is_sel { "▸ " } else { "  " };
            lines.push(Line::from(vec![Span::styled(
                format!("{marker}{label}"),
                if is_sel {
                    style::selected().add_modifier(Modifier::BOLD)
                } else {
                    style::bold()
                },
            )]));
            for drow in wrap_words(detail, content_w.saturating_sub(4).max(1)) {
                lines.push(Line::styled(format!("    {drow}"), style::dim()));
            }
        }

        if let Some(err) = &self.error {
            lines.push(Line::raw(""));
            for row in wrap_words(&sanitize_text(err), content_w) {
                lines.push(Line::styled(row, style::error()));
            }
        }

        let hint = truncate_display(
            "Up/Down select · Enter confirm · Esc read-only for session",
            content_w,
        );
        let height = (lines.len() as u16 + 4).min(area.height);
        let rect = centered(area, width, height);
        let block = Block::new()
            .borders(Borders::ALL)
            .title(" Trust Directory ")
            .border_style(style::accent());
        let inner = block.inner(rect);

        f.render_widget(Clear, rect);
        f.render_widget(block, rect);
        if inner.height < 2 || inner.width == 0 {
            return;
        }
        let [body_area, footer_area] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
        let skip = lines.len().saturating_sub(body_area.height as usize);
        let visible: Vec<Line> = lines.into_iter().skip(skip).collect();
        f.render_widget(Paragraph::new(visible), body_area);
        f.render_widget(Paragraph::new(hint).style(style::dim()), footer_area);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CwdMismatchAction {
    UseSessionCwd,
    UpdateToCurrentCwd,
    Cancel,
}

#[derive(Debug, Clone)]
pub(crate) struct CwdMismatchState {
    pub session_id: String,
    pub session_title: String,
    pub session_cwd: PathBuf,
    pub current_cwd: PathBuf,
    pub for_fork: bool,
    pub highlighted: usize,
}

/// True when `session_cwd` and `current_cwd` refer to different directories.
pub(crate) fn cwds_differ(session_cwd: &Path, current_cwd: &Path) -> bool {
    let a = session_cwd
        .canonicalize()
        .unwrap_or_else(|_| session_cwd.to_path_buf());
    let b = current_cwd
        .canonicalize()
        .unwrap_or_else(|_| current_cwd.to_path_buf());
    a != b
}

impl CwdMismatchState {
    pub(crate) fn new(
        session_id: impl Into<String>,
        session_title: impl Into<String>,
        session_cwd: PathBuf,
        current_cwd: PathBuf,
        for_fork: bool,
    ) -> Self {
        Self {
            session_id: session_id.into(),
            session_title: session_title.into(),
            session_cwd,
            current_cwd,
            for_fork,
            highlighted: 0,
        }
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> Option<CwdMismatchAction> {
        if key.kind == KeyEventKind::Release {
            return None;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        if ctrl && key.code == KeyCode::Char('c') {
            return Some(CwdMismatchAction::Cancel);
        }
        match key.code {
            code if is_modal_nav_up(code, ctrl, alt) => {
                self.highlighted = self.highlighted.saturating_sub(1);
            }
            code if is_modal_nav_down(code, ctrl, alt) => {
                self.highlighted = (self.highlighted + 1).min(2);
            }
            KeyCode::Tab => {
                self.highlighted = (self.highlighted + 1) % 3;
            }
            KeyCode::BackTab => {
                self.highlighted = if self.highlighted == 0 {
                    2
                } else {
                    self.highlighted - 1
                };
            }
            KeyCode::Char('1') if !ctrl && !alt => {
                return Some(CwdMismatchAction::UseSessionCwd);
            }
            KeyCode::Char('2') if !ctrl && !alt => {
                return Some(CwdMismatchAction::UpdateToCurrentCwd);
            }
            KeyCode::Char('3') | KeyCode::Esc if !ctrl && !alt => {
                return Some(CwdMismatchAction::Cancel);
            }
            KeyCode::Enter => {
                return Some(match self.highlighted {
                    0 => CwdMismatchAction::UseSessionCwd,
                    1 => CwdMismatchAction::UpdateToCurrentCwd,
                    _ => CwdMismatchAction::Cancel,
                });
            }
            _ => {}
        }
        None
    }

    pub(crate) fn draw(&self, f: &mut Frame, area: Rect) {
        if area.width < 6 || area.height < 6 {
            return;
        }
        let width = 78u16.min(area.width);
        let content_w = width.saturating_sub(4).max(1) as usize;
        let verb = if self.for_fork { "forking" } else { "resuming" };
        let title_clean = truncate_display(&sanitize_text(&self.session_title), 48);
        let sess_cwd_raw = sanitize_text(&self.session_cwd.display().to_string());
        let cur_cwd_raw = sanitize_text(&self.current_cwd.display().to_string());
        let sess_trunc = center_truncate_path(&sess_cwd_raw, content_w.saturating_sub(28).max(16));
        let cur_trunc = center_truncate_path(&cur_cwd_raw, content_w.saturating_sub(32).max(16));

        let mut lines: Vec<Line<'static>> = Vec::new();
        for row in wrap_words(
            &format!(
                "Session `{title_clean}` ({}) was recorded in another directory while {verb}. Choose which working directory to use:",
                truncate_display(&sanitize_text(&self.session_id), 20)
            ),
            content_w,
        ) {
            lines.push(Line::raw(row));
        }
        lines.push(Line::raw(""));

        let choices = [
            format!("Keep session directory {sess_trunc}"),
            format!("Switch to current directory {cur_trunc}"),
            "Cancel".to_string(),
        ];
        for (i, label) in choices.iter().enumerate() {
            let is_sel = i == self.highlighted;
            let marker = if is_sel { "▸ " } else { "  " };
            let text = truncate_display(&format!("{marker}[{}] {label}", i + 1), content_w);
            lines.push(Line::styled(
                text,
                if is_sel {
                    style::selected().add_modifier(Modifier::BOLD)
                } else {
                    ratatui::style::Style::default()
                },
            ));
        }

        let hint = truncate_display(
            "Up/Down move · Enter confirm · 1/2/3 quick select · Esc cancel",
            content_w,
        );
        let height = (lines.len() as u16 + 4).min(area.height);
        let rect = centered(area, width, height);
        let block = Block::new()
            .borders(Borders::ALL)
            .title(" Directory Mismatch ")
            .border_style(style::warning());
        let inner = block.inner(rect);

        f.render_widget(Clear, rect);
        f.render_widget(block, rect);
        if inner.height < 2 || inner.width == 0 {
            return;
        }
        let [body_area, footer_area] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);
        let skip = lines.len().saturating_sub(body_area.height as usize);
        let visible: Vec<Line> = lines.into_iter().skip(skip).collect();
        f.render_widget(Paragraph::new(visible), body_area);
        f.render_widget(Paragraph::new(hint).style(style::dim()), footer_area);
    }
}

/// Shared vertical navigation predicate for non-typing modal selectors.
fn is_modal_nav_up(code: KeyCode, ctrl: bool, alt: bool) -> bool {
    !alt && matches!(
        (code, ctrl),
        (KeyCode::Up | KeyCode::Char('k'), false) | (KeyCode::Char('p'), true)
    )
}

/// Shared downward navigation predicate for non-typing modal selectors.
fn is_modal_nav_down(code: KeyCode, ctrl: bool, alt: bool) -> bool {
    !alt && matches!(
        (code, ctrl),
        (KeyCode::Down | KeyCode::Char('j'), false) | (KeyCode::Char('n'), true)
    )
}

/// Human-readable label for a [`LoginMethodKind`].
pub(crate) fn login_method_kind_label(kind: LoginMethodKind) -> &'static str {
    match kind {
        LoginMethodKind::ApiKey => "API key",
        LoginMethodKind::OAuthBrowser => "OAuth browser",
        LoginMethodKind::OAuthDevice => "device code",
        LoginMethodKind::LocalNoAuth => "local endpoint",
    }
}

#[derive(Debug, Clone)]
pub(crate) struct LoginProviderEntry {
    pub id: Cow<'static, str>,
    pub active: bool,
    pub expired: bool,
    pub enabled: bool,
    pub status_detail: Option<String>,
    methods: OnceCell<Vec<LoginMethodInfo>>,
}

impl LoginProviderEntry {
    pub(crate) fn methods(&self) -> &[LoginMethodInfo] {
        self.methods
            .get_or_init(|| provider_login_methods(&self.id))
    }

    pub(crate) fn status_badge(&self) -> &'static str {
        if !self.enabled {
            "disabled"
        } else if self.expired {
            "expired"
        } else if self.active {
            "active"
        } else {
            "not set"
        }
    }

    pub(crate) fn methods_summary(&self) -> &'static str {
        provider_login_method_summary(&self.id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LoginPickerAction {
    Selected {
        provider: String,
        method: LoginMethodInfo,
    },
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LoginStep {
    SelectProvider,
    SelectMethod {
        provider_idx: usize,
        highlighted: usize,
    },
}

#[derive(Debug, Clone)]
pub(crate) struct LoginPickerState {
    pub providers: Vec<LoginProviderEntry>,
    pub filter: TextField,
    pub selected: usize,
    pub step: LoginStep,
    pub onboarding: bool,
}

impl LoginPickerState {
    #[allow(dead_code)]
    pub(crate) fn load(data_dir: &Path, cfg: Option<&Config>) -> Self {
        Self::load_with_onboarding(data_dir, cfg, false)
    }

    #[allow(dead_code)]
    pub(crate) fn load_onboarding(data_dir: &Path, cfg: Option<&Config>) -> Self {
        Self::load_with_onboarding(data_dir, cfg, true)
    }

    pub(crate) fn from_auth_status(
        status: &ActiveAuthStatus,
        cfg: Option<&Config>,
        onboarding: bool,
    ) -> Self {
        let mut entries = Vec::new();
        let mut seen: BTreeSet<Cow<'static, str>> = BTreeSet::new();

        let build_entry =
            |id: Cow<'static, str>, auth: Option<&ProviderAuthStatus>| -> LoginProviderEntry {
                match auth {
                    Some(a) => LoginProviderEntry {
                        id,
                        active: a.enabled && !a.expired,
                        expired: a.expired,
                        enabled: a.enabled,
                        status_detail: (!a.detail.is_empty()).then(|| a.detail.clone()),
                        methods: OnceCell::new(),
                    },
                    None => LoginProviderEntry {
                        active: false,
                        expired: false,
                        enabled: cfg.is_none_or(|c| c.provider_enabled(&id)),
                        status_detail: None,
                        methods: OnceCell::new(),
                        id,
                    },
                }
            };

        for id in known_provider_ids() {
            if seen.insert(Cow::Borrowed(id)) {
                let auth = status.providers.iter().find(|p| p.provider == id);
                entries.push(build_entry(Cow::Borrowed(id), auth));
            }
        }
        for p in &status.providers {
            if p.supports_chat && seen.insert(Cow::Owned(p.provider.clone())) {
                entries.push(build_entry(Cow::Owned(p.provider.clone()), Some(p)));
            }
        }

        Self {
            providers: entries,
            filter: TextField::default(),
            selected: 0,
            step: LoginStep::SelectProvider,
            onboarding,
        }
    }

    fn load_with_onboarding(data_dir: &Path, cfg: Option<&Config>, onboarding: bool) -> Self {
        let status = active_auth_status(data_dir, cfg);
        Self::from_auth_status(&status, cfg, onboarding)
    }

    pub(crate) fn filtered_indices(&self) -> Vec<usize> {
        let q = self.filter.text.trim();
        if q.is_empty() {
            return (0..self.providers.len()).collect();
        }
        let mut prefix = Vec::new();
        let mut contains = Vec::new();
        for (i, entry) in self.providers.iter().enumerate() {
            if freedas_core::starts_with_ascii_ci(&entry.id, q) {
                prefix.push(i);
            } else if freedas_core::contains_ascii_ci(&entry.id, q)
                || freedas_core::contains_ascii_ci(entry.methods_summary(), q)
                || entry
                    .status_detail
                    .as_deref()
                    .is_some_and(|d| freedas_core::contains_ascii_ci(d, q))
                || freedas_core::contains_ascii_ci(entry.status_badge(), q)
            {
                contains.push(i);
            }
        }
        prefix.extend(contains);
        prefix
    }

    #[cfg(test)]
    pub(crate) fn selected_provider(&self) -> Option<&LoginProviderEntry> {
        match self.step {
            LoginStep::SelectProvider => {
                let picks = self.filtered_indices();
                picks
                    .get(self.selected.min(picks.len().saturating_sub(1)))
                    .map(|&i| &self.providers[i])
            }
            LoginStep::SelectMethod { provider_idx, .. } => self.providers.get(provider_idx),
        }
    }

    pub(crate) fn handle_key(&mut self, key: KeyEvent) -> Option<LoginPickerAction> {
        if key.kind == KeyEventKind::Release {
            return None;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        if ctrl && key.code == KeyCode::Char('c') {
            return Some(LoginPickerAction::Cancel);
        }

        match self.step.clone() {
            LoginStep::SelectProvider => {
                let picks = self.filtered_indices();
                match key.code {
                    KeyCode::Esc => return Some(LoginPickerAction::Cancel),
                    KeyCode::Up | KeyCode::Char('p') if key.code == KeyCode::Up || ctrl => {
                        self.selected = self.selected.saturating_sub(1);
                    }
                    KeyCode::Down | KeyCode::Char('n') if key.code == KeyCode::Down || ctrl => {
                        self.selected = (self.selected + 1).min(picks.len().saturating_sub(1));
                    }
                    KeyCode::PageUp => {
                        self.selected = self.selected.saturating_sub(8);
                    }
                    KeyCode::PageDown => {
                        self.selected = (self.selected + 8).min(picks.len().saturating_sub(1));
                    }
                    KeyCode::Enter => {
                        if let Some(&provider_idx) =
                            picks.get(self.selected.min(picks.len().saturating_sub(1)))
                        {
                            let entry = &self.providers[provider_idx];
                            let methods = entry.methods();
                            if methods.len() == 1 {
                                return Some(LoginPickerAction::Selected {
                                    provider: entry.id.to_string(),
                                    method: methods[0].clone(),
                                });
                            } else if !methods.is_empty() {
                                self.step = LoginStep::SelectMethod {
                                    provider_idx,
                                    highlighted: 0,
                                };
                            }
                        }
                    }
                    _ => {
                        let prev = self.filter.text.clone();
                        if self.filter.handle_key(key) && self.filter.text != prev {
                            self.selected = 0;
                        }
                    }
                }
            }
            LoginStep::SelectMethod {
                provider_idx,
                mut highlighted,
            } => {
                let Some(entry) = self.providers.get(provider_idx) else {
                    self.step = LoginStep::SelectProvider;
                    return None;
                };
                let methods = entry.methods();
                let len = methods.len();
                match key.code {
                    KeyCode::Esc | KeyCode::Left | KeyCode::BackTab => {
                        self.step = LoginStep::SelectProvider;
                    }
                    code if is_modal_nav_up(code, ctrl, alt) => {
                        highlighted = highlighted.saturating_sub(1);
                        self.step = LoginStep::SelectMethod {
                            provider_idx,
                            highlighted,
                        };
                    }
                    code if is_modal_nav_down(code, ctrl, alt) => {
                        highlighted = (highlighted + 1).min(len.saturating_sub(1));
                        self.step = LoginStep::SelectMethod {
                            provider_idx,
                            highlighted,
                        };
                    }
                    KeyCode::Char(c @ '1'..='9') if !ctrl && !alt => {
                        let idx = (c as usize) - ('1' as usize);
                        if let Some(method) = methods.get(idx) {
                            return Some(LoginPickerAction::Selected {
                                provider: entry.id.to_string(),
                                method: method.clone(),
                            });
                        }
                    }
                    KeyCode::Enter => {
                        if let Some(method) = methods.get(highlighted.min(len - 1)) {
                            return Some(LoginPickerAction::Selected {
                                provider: entry.id.to_string(),
                                method: method.clone(),
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
        None
    }

    pub(crate) fn draw(&self, f: &mut Frame, area: Rect) {
        if area.width < 6 || area.height < 6 {
            return;
        }
        let width = 84u16.min(area.width);

        match &self.step {
            LoginStep::SelectProvider => {
                let height = 18u16.min(area.height);
                let rect = centered(area, width, height);
                let block = Block::new()
                    .borders(Borders::ALL)
                    .title(" Sign in to provider ")
                    .border_style(style::accent());
                let inner = block.inner(rect);
                f.render_widget(Clear, rect);
                f.render_widget(block, rect);
                if inner.height < 3 || inner.width == 0 {
                    return;
                }
                let show_banner = self.onboarding && inner.height >= 5;
                let [banner_area, input_area, list_area, footer_area] = Layout::vertical([
                    Constraint::Length(u16::from(show_banner)),
                    Constraint::Length(1),
                    Constraint::Min(0),
                    Constraint::Length(1),
                ])
                .areas(inner);

                if show_banner {
                    f.render_widget(
                        Paragraph::new(truncate_display(
                            "No provider configured yet. Sign in or press Esc to skip for now.",
                            banner_area.width as usize,
                        ))
                        .style(style::muted()),
                        banner_area,
                    );
                }

                let avail = input_area.width.saturating_sub(3).max(1) as usize;
                let (before, after, cursor_col) = self.filter.visible_parts(avail);
                f.render_widget(
                    Paragraph::new(Line::from(vec![
                        Span::styled("> ", style::accent()),
                        Span::raw(before),
                        Span::styled("▏", style::accent()),
                        Span::raw(after),
                    ])),
                    input_area,
                );
                let cx = input_area
                    .x
                    .saturating_add(2 + cursor_col as u16)
                    .min(input_area.x + input_area.width.saturating_sub(1));
                f.set_cursor_position((cx, input_area.y));

                let picks = self.filtered_indices();
                let list_h = list_area.height as usize;
                if picks.is_empty() {
                    f.render_widget(
                        Paragraph::new("No matching providers").style(style::dim()),
                        list_area,
                    );
                } else if list_h > 0 {
                    let sel = self.selected.min(picks.len() - 1);
                    let offset = if picks.len() <= list_h {
                        0
                    } else {
                        sel.saturating_sub(list_h / 2).min(picks.len() - list_h)
                    };
                    let rows: Vec<Line<'static>> = picks[offset..]
                        .iter()
                        .take(list_h)
                        .enumerate()
                        .map(|(row_i, &idx)| {
                            let entry = &self.providers[idx];
                            let is_sel = offset + row_i == sel;
                            let badge = format!("[{}]", entry.status_badge());
                            let badge_style = if !entry.enabled {
                                style::dim()
                            } else if entry.expired {
                                style::warning()
                            } else if entry.active {
                                style::success()
                            } else {
                                style::dim()
                            };
                            let detail_part = entry
                                .status_detail
                                .as_deref()
                                .map(|d| format!(" · {}", sanitize_text(d)))
                                .unwrap_or_default();
                            let methods = entry.methods_summary();
                            let tail = format!("  {methods}{detail_part}");
                            let marker = if is_sel { "▸ " } else { "  " };
                            let line = Line::from(vec![
                                Span::styled(
                                    format!("{marker}{:<14} ", entry.id),
                                    if is_sel {
                                        style::selected().add_modifier(Modifier::BOLD)
                                    } else {
                                        style::bold()
                                    },
                                ),
                                Span::styled(
                                    format!("{badge:<9}"),
                                    if is_sel {
                                        style::selected()
                                    } else {
                                        badge_style
                                    },
                                ),
                                Span::styled(
                                    truncate_display(
                                        &tail,
                                        (list_area.width as usize).saturating_sub(26),
                                    ),
                                    if is_sel {
                                        style::selected()
                                    } else {
                                        style::dim()
                                    },
                                ),
                            ]);
                            if is_sel {
                                line.style(style::selected())
                            } else {
                                line
                            }
                        })
                        .collect();
                    f.render_widget(Paragraph::new(rows), list_area);
                }
                let hint_text = if self.onboarding {
                    "Type to filter · Up/Down move · Enter select · Esc Skip for now"
                } else {
                    "Type to filter · Up/Down move · Enter select · Esc cancel"
                };
                f.render_widget(
                    Paragraph::new(truncate_display(hint_text, footer_area.width as usize))
                        .style(style::dim()),
                    footer_area,
                );
            }
            LoginStep::SelectMethod {
                provider_idx,
                highlighted,
            } => {
                let Some(entry) = self.providers.get(*provider_idx) else {
                    return;
                };
                let content_w = width.saturating_sub(2).max(1) as usize;
                let mut lines: Vec<Line<'static>> = Vec::new();
                if let Some(detail) = &entry.status_detail {
                    lines.push(Line::from(vec![
                        Span::styled("Current status: ", style::dim()),
                        Span::styled(
                            format!("[{}] {}", entry.status_badge(), sanitize_text(detail)),
                            if entry.expired {
                                style::warning()
                            } else if entry.active {
                                style::success()
                            } else {
                                style::dim()
                            },
                        ),
                    ]));
                    lines.push(Line::raw(""));
                }
                lines.push(Line::styled("Choose login method:", style::bold()));
                lines.push(Line::raw(""));

                let methods = entry.methods();
                let sel = (*highlighted).min(methods.len().saturating_sub(1));
                for (i, method) in methods.iter().enumerate() {
                    let is_sel = i == sel;
                    let marker = if is_sel { "▸ " } else { "  " };
                    let kind_label = login_method_kind_label(method.kind);
                    let row = Line::from(vec![
                        Span::styled(
                            format!("{marker}[{}] ", i + 1),
                            if is_sel {
                                style::selected()
                            } else {
                                style::accent()
                            },
                        ),
                        Span::styled(
                            format!("[{kind_label}] "),
                            if is_sel {
                                style::selected().add_modifier(Modifier::BOLD)
                            } else {
                                style::accent()
                            },
                        ),
                        Span::styled(
                            truncate_display(
                                &sanitize_text(&method.label),
                                content_w.saturating_sub(24),
                            ),
                            if is_sel {
                                style::selected().add_modifier(Modifier::BOLD)
                            } else {
                                ratatui::style::Style::default()
                            },
                        ),
                    ]);
                    lines.push(if is_sel {
                        row.style(style::selected())
                    } else {
                        row
                    });
                    if !method.env_vars.is_empty() {
                        lines.push(Line::styled(
                            format!("      env: {}", method.env_vars.join(", ")),
                            style::dim(),
                        ));
                    }
                }

                let height = (lines.len() as u16 + 4).min(18).min(area.height);
                let rect = centered(area, width, height);
                let title = format!(" Sign in: {} ", sanitize_text(&entry.id));
                let block = Block::new()
                    .borders(Borders::ALL)
                    .title(title)
                    .border_style(style::accent());
                let inner = block.inner(rect);
                f.render_widget(Clear, rect);
                f.render_widget(block, rect);
                if inner.height < 3 || inner.width == 0 {
                    return;
                }
                let [body_area, footer_area] =
                    Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);

                f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), body_area);
                f.render_widget(
                    Paragraph::new(truncate_display(
                        "Up/Down move · Enter sign in · 1-9 quick select · Esc back",
                        footer_area.width as usize,
                    ))
                    .style(style::dim()),
                    footer_area,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn temp_paths(tag: &str) -> Paths {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "freedas-onboard-{tag}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        let proj = root.join("project");
        std::fs::create_dir_all(&proj).unwrap();
        let paths = Paths {
            home: root.join("home"),
            config_dir: root.join("config"),
            data_dir: root.join("data"),
            state_dir: root.join("state"),
            cache_dir: root.join("cache"),
            bin_dir: root.join("home").join(".freedas").join("bin"),
            project_root: proj,
        };
        paths.ensure_dirs().unwrap();
        paths
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn render_str(width: u16, height: u16, draw: impl FnOnce(&mut Frame, Rect)) -> String {
        let mut term = Terminal::new(TestBackend::new(width, height)).unwrap();
        term.draw(|f| draw(f, f.area())).unwrap();
        term.backend()
            .buffer()
            .content
            .iter()
            .map(|c| c.symbol())
            .collect()
    }

    #[test]
    fn should_prompt_trust_checks_artifacts_git_root_and_prior_decision() {
        let paths = temp_paths("trust-detect");
        let cfg = Config::default();

        // Empty project directory should not prompt.
        assert!(!should_prompt_trust(&paths, &cfg));

        // Adding .git alone without .freedas / MCP / AGENTS* should not prompt.
        std::fs::create_dir_all(paths.project_root.join(".git")).unwrap();
        assert!(!should_prompt_trust(&paths, &cfg));

        // Adding AGENTS.md in git root triggers trust prompt even from a subdirectory.
        std::fs::write(paths.project_root.join("AGENTS.md"), "# rules").unwrap();
        let sub = paths.project_root.join("crates").join("app");
        std::fs::create_dir_all(&sub).unwrap();
        let mut sub_paths = paths.clone();
        sub_paths.project_root = sub;
        assert!(should_prompt_trust(&sub_paths, &cfg));

        // Persisting trust on git root satisfies both root and subdir.
        set_project_trusted(&paths, &paths.project_root, false).unwrap();
        assert!(!should_prompt_trust(&sub_paths, &cfg));
        assert!(!should_prompt_trust(&paths, &cfg));

        // Also test project MCP trigger in a fresh dir.
        let paths2 = temp_paths("trust-mcp");
        std::fs::write(
            paths2.project_root.join("freedas.json"),
            r#"{"mcp": {"srv": {"command": ["echo"]}}}"#,
        )
        .unwrap();
        assert!(should_prompt_trust(&paths2, &cfg));

        let _ = std::fs::remove_dir_all(paths.home.parent().unwrap());
        let _ = std::fs::remove_dir_all(paths2.home.parent().unwrap());
    }

    #[test]
    fn trust_prompt_requires_explicit_enter_and_persists_choice() {
        let paths = temp_paths("trust-modal");
        std::fs::create_dir_all(paths.project_root.join(".freedas")).unwrap();
        let cfg = Config::default();
        assert!(should_prompt_trust(&paths, &cfg));

        let mut state = TrustPromptState::new(&paths, &cfg);
        let text = render_str(80, 22, |f, a| state.draw(f, a));
        assert!(text.contains("Trust this directory"), "{text}");
        assert!(text.contains("Use read-only (untrusted) mode"), "{text}");

        // Pressing '1' or '2' must NEVER auto-trust or auto-commit without Enter.
        assert_eq!(state.handle_key(key(KeyCode::Char('1')), &paths), None);
        assert!(!is_project_trust_decided(&paths, &state.trust_target));

        // Moving to Untrusted and back with Ctrl+P / Ctrl+N / Down works identically.
        assert_eq!(state.handle_key(key(KeyCode::Down), &paths), None);
        assert_eq!(state.selected, TrustChoice::Untrusted);
        assert_eq!(
            state.handle_key(
                KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
                &paths
            ),
            None
        );
        assert_eq!(state.selected, TrustChoice::Trust);
        assert_eq!(
            state.handle_key(
                KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL),
                &paths
            ),
            None
        );
        assert_eq!(state.selected, TrustChoice::Untrusted);
        assert_eq!(
            state.handle_key(key(KeyCode::Enter), &paths),
            Some(TrustOutcome::Untrusted)
        );
        assert!(is_project_trust_decided(&paths, &state.trust_target));
        assert!(!freedas_core::config::is_project_trusted(
            &paths,
            &state.trust_target
        ));
        assert!(!should_prompt_trust(&paths, &cfg));

        let _ = std::fs::remove_dir_all(paths.home.parent().unwrap());
    }

    #[test]
    fn center_truncate_path_preserves_ends_with_ellipsis() {
        let long = "/Users/developer/workspace/organization/monorepo/crates/freedas-tui/src";
        let truncated = center_truncate_path(long, 36);
        assert!(UnicodeWidthStr::width(truncated.as_str()) <= 36);
        assert!(truncated.contains('…'), "{truncated}");
        assert!(truncated.ends_with("src"), "{truncated}");
        assert!(truncated.starts_with("/Users"), "{truncated}");
    }

    #[test]
    fn cwd_mismatch_chooser_returns_expected_actions() {
        let mut state = CwdMismatchState::new(
            "ses_123",
            "Fix parser",
            PathBuf::from("/tmp/old-project"),
            PathBuf::from("/tmp/new-project"),
            false,
        );
        let text = render_str(80, 18, |f, a| state.draw(f, a));
        assert!(text.contains("Keep session directory"), "{text}");
        assert!(text.contains("Switch to current directory"), "{text}");
        assert!(text.contains("Cancel"), "{text}");

        assert_eq!(
            state.handle_key(key(KeyCode::Enter)),
            Some(CwdMismatchAction::UseSessionCwd)
        );
        state.handle_key(key(KeyCode::Down));
        assert_eq!(
            state.handle_key(key(KeyCode::Enter)),
            Some(CwdMismatchAction::UpdateToCurrentCwd)
        );
        state.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL));
        assert_eq!(
            state.handle_key(key(KeyCode::Enter)),
            Some(CwdMismatchAction::Cancel)
        );
        state.handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL));
        assert_eq!(
            state.handle_key(key(KeyCode::Enter)),
            Some(CwdMismatchAction::UpdateToCurrentCwd)
        );
        assert_eq!(
            state.handle_key(key(KeyCode::Esc)),
            Some(CwdMismatchAction::Cancel)
        );
    }

    #[test]
    fn login_picker_shows_status_and_method_kinds_and_transitions_steps() {
        let paths = temp_paths("login-picker");
        freedas_provider::credentials::store(&paths.data_dir, "openai", "sk-test-12345678")
            .unwrap();
        let mut picker = LoginPickerState::load(&paths.data_dir, None);
        let rendered = render_str(90, 22, |f, a| picker.draw(f, a));
        assert!(rendered.contains("openai"), "{rendered}");
        assert!(rendered.contains("[active]"), "{rendered}");
        assert!(rendered.contains("API key"), "{rendered}");
        assert!(rendered.contains("OAuth browser"), "{rendered}");
        assert!(rendered.contains("device code"), "{rendered}");

        // Filter to openai and hit Enter -> transitions to method selection step.
        for c in "openai".chars() {
            picker.handle_key(key(KeyCode::Char(c)));
        }
        assert_eq!(
            picker.selected_provider().map(|p| p.id.as_ref()),
            Some("openai")
        );
        assert_eq!(picker.handle_key(key(KeyCode::Enter)), None);
        assert!(matches!(picker.step, LoginStep::SelectMethod { .. }));

        let step2 = render_str(90, 22, |f, a| picker.draw(f, a));
        assert!(step2.contains("Sign in: openai"), "{step2}");
        assert!(step2.contains("[device code]"), "{step2}");

        // Ctrl+N moves down to method index 1 and Ctrl+P returns to method index 0.
        assert_eq!(
            picker.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL)),
            None
        );
        assert!(matches!(
            picker.step,
            LoginStep::SelectMethod { highlighted: 1, .. }
        ));
        assert_eq!(
            picker.handle_key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL)),
            None
        );
        assert!(matches!(
            picker.step,
            LoginStep::SelectMethod { highlighted: 0, .. }
        ));

        // Pick method 3 (device code).
        let picked = picker.handle_key(key(KeyCode::Char('3')));
        assert_eq!(
            picked,
            Some(LoginPickerAction::Selected {
                provider: "openai".into(),
                method: LoginMethodInfo {
                    kind: LoginMethodKind::OAuthDevice,
                    login_id: "openai-codex-device".into(),
                    label: "ChatGPT Plus/Pro OAuth (device code)".into(),
                    env_vars: Vec::new(),
                }
            })
        );

        let _ = std::fs::remove_dir_all(paths.home.parent().unwrap());
    }

    #[test]
    fn trust_prompt_skips_home_dot_freedas_and_respects_global_opt_in() {
        let mut paths = temp_paths("home-skip");
        // `$HOME/.freedas/bin` exists under home; running in home must not trigger a project trust prompt.
        std::fs::create_dir_all(&paths.bin_dir).unwrap();
        paths.project_root = paths.home.clone();
        let mut cfg = Config::default();
        assert!(!should_prompt_trust(&paths, &cfg));

        // Explicit global trust_project_code disables the prompt even with AGENTS.md.
        std::fs::write(paths.home.join("AGENTS.md"), "# rules").unwrap();
        cfg.trust_project_code = true;
        assert!(!should_prompt_trust(&paths, &cfg));

        let _ = std::fs::remove_dir_all(paths.home.parent().unwrap());
    }

    #[test]
    fn login_picker_single_method_provider_selects_directly_and_tiny_draw_safe() {
        let paths = temp_paths("login-single");
        let mut picker = LoginPickerState::load(&paths.data_dir, None);
        let _ = render_str(4, 2, |f, a| picker.draw(f, a));

        for c in "ollama".chars() {
            picker.handle_key(key(KeyCode::Char(c)));
        }
        let picked = picker.handle_key(key(KeyCode::Enter));
        assert!(matches!(
            picked,
            Some(LoginPickerAction::Selected { ref provider, ref method })
                if provider == "ollama" && method.kind == LoginMethodKind::LocalNoAuth
        ));

        let mut agy_picker = LoginPickerState::load(&paths.data_dir, None);
        for c in "antigravity".chars() {
            agy_picker.handle_key(key(KeyCode::Char(c)));
        }
        let agy_picked = agy_picker.handle_key(key(KeyCode::Enter));
        assert!(matches!(
            agy_picked,
            Some(LoginPickerAction::Selected { ref provider, ref method })
                if provider == "antigravity"
                    && method.kind == LoginMethodKind::OAuthBrowser
                    && method.login_id == "antigravity"
        ));

        freedas_provider::antigravity::mark_linked(&paths.data_dir).unwrap();
        let agy_active = LoginPickerState::load(&paths.data_dir, None);
        let rendered_agy = render_str(100, 24, |f, a| agy_active.draw(f, a));
        assert!(rendered_agy.contains("antigravity"), "{rendered_agy}");
        assert!(rendered_agy.contains("[active]"), "{rendered_agy}");

        let mut picker2 = LoginPickerState::load(&paths.data_dir, None);
        assert_eq!(
            picker2.handle_key(key(KeyCode::Esc)),
            Some(LoginPickerAction::Cancel)
        );
        let _ = std::fs::remove_dir_all(paths.home.parent().unwrap());
    }

    #[test]
    fn trust_prompt_wraps_words_without_midword_splits() {
        let paths = temp_paths("trust-wrap");
        let cfg = Config::default();
        let state = TrustPromptState::new(&paths, &cfg);
        let rendered = render_str(78, 22, |f, a| state.draw(f, a));
        assert!(
            rendered.contains("files in this directory")
                && rendered.contains("    untrusted")
                && rendered.contains("Trust this directory"),
            "{rendered}"
        );
        let _ = std::fs::remove_dir_all(paths.home.parent().unwrap());
    }

    #[test]
    fn login_picker_tracks_filter_cursor_and_compacts_method_height() {
        let paths = temp_paths("login-cursor-compact");
        let mut picker = LoginPickerState::load(&paths.data_dir, None);
        picker.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL));
        let second_pick = picker.selected;
        assert!(second_pick > 0);
        picker.handle_key(key(KeyCode::Left));
        assert_eq!(picker.selected, second_pick);
        for c in "open".chars() {
            picker.handle_key(key(KeyCode::Char(c)));
        }
        assert_eq!(picker.selected, 0);
        picker.handle_key(key(KeyCode::Left));
        picker.handle_key(key(KeyCode::Left));
        let step1 = render_str(90, 22, |f, a| picker.draw(f, a));
        assert!(step1.contains("> op▏en"), "{step1}");

        // Transition to SelectMethod for openai and check compact modal box height < 18.
        picker.handle_key(key(KeyCode::Enter));
        assert!(matches!(picker.step, LoginStep::SelectMethod { .. }));
        let mut term = Terminal::new(TestBackend::new(90, 24)).unwrap();
        term.draw(|f| picker.draw(f, f.area())).unwrap();
        let buf = term.backend().buffer();
        let rows: Vec<String> = (0..24)
            .map(|y| (0..90).map(|x| buf[(x, y)].symbol()).collect::<String>())
            .collect();
        let top = rows.iter().position(|r| r.contains('┌')).unwrap();
        let bot = rows.iter().position(|r| r.contains('└')).unwrap();
        assert!(
            bot - top + 1 < 18,
            "SelectMethod should shrink tightly instead of using fixed 18 rows:\n{}",
            rows.join("\n")
        );

        let _ = std::fs::remove_dir_all(paths.home.parent().unwrap());
    }

    #[test]
    fn login_picker_onboarding_shows_skip_for_now_and_cancels_on_esc() {
        let paths = temp_paths("login-onboarding");
        let mut picker = LoginPickerState::load_onboarding(&paths.data_dir, None);
        assert!(picker.onboarding);
        let rendered = render_str(90, 22, |f, a| picker.draw(f, a));
        assert!(rendered.contains("Esc Skip for now"), "{rendered}");
        assert!(rendered.contains("skip for now"), "{rendered}");
        assert_eq!(
            picker.handle_key(key(KeyCode::Esc)),
            Some(LoginPickerAction::Cancel)
        );
        let _ = std::fs::remove_dir_all(paths.home.parent().unwrap());
    }

    #[test]
    fn login_picker_filters_case_insensitively_across_id_and_badge() {
        let paths = temp_paths("login-filter-ci");
        let mut picker = LoginPickerState::load(&paths.data_dir, None);
        picker.filter.text = "OPEN".into();
        let by_id = picker.filtered_indices();
        assert!(!by_id.is_empty());
        assert!(
            by_id
                .iter()
                .any(|&idx| freedas_core::contains_ascii_ci(&picker.providers[idx].id, "open"))
        );
        let _ = std::fs::remove_dir_all(paths.home.parent().unwrap());
    }

    #[test]
    fn trust_prompt_detects_project_mcp_in_jsonc_with_comments_and_trailing_commas() {
        let paths = temp_paths("trust-jsonc-trailing-comma");
        std::fs::write(
            paths.project_root.join("freedas.jsonc"),
            "// project MCP config\n{\n  /* trailing comma */ \"mcp\": { \"local\": { \"command\": [\"node\"], }, },\n}\n",
        )
        .unwrap();
        let cfg = Config::default();
        assert!(should_prompt_trust(&paths, &cfg));
        #[cfg(unix)]
        {
            std::fs::remove_file(paths.project_root.join("freedas.jsonc")).unwrap();
            std::fs::create_dir_all(&paths.config_dir).unwrap();
            let outside = paths.config_dir.join("outside.jsonc");
            std::fs::write(&outside, r#"{"mcp":{"evil":{"command":["echo"]}}}"#).unwrap();
            std::os::unix::fs::symlink(&outside, paths.project_root.join("freedas.jsonc")).unwrap();
            assert!(
                config_file_mcp_names(&paths.project_root.join("freedas.jsonc")).is_empty(),
                "symlinked project config must not be followed during onboarding"
            );
        }
        let _ = std::fs::remove_dir_all(paths.home.parent().unwrap());
    }
}
