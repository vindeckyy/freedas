use std::sync::atomic::{AtomicU8, Ordering};

use ratatui::style::{Color, Modifier, Style};

const THEME_DARK: u8 = 0;
const THEME_LIGHT: u8 = 1;
const THEME_HIGH_CONTRAST: u8 = 2;
const THEME_MONO: u8 = 3;

static ACTIVE_THEME: AtomicU8 = AtomicU8::new(THEME_DARK);

pub(crate) fn set_theme(name: &str) -> Option<&'static str> {
    const THEMES: &[(&[&str], u8, &str)] = &[
        (&["dark", "default"], THEME_DARK, "dark"),
        (&["light"], THEME_LIGHT, "light"),
        (
            &["high-contrast", "hc"],
            THEME_HIGH_CONTRAST,
            "high-contrast",
        ),
        (&["mono", "monochrome"], THEME_MONO, "mono"),
    ];
    let trimmed = name.trim();
    let &(_, code, canonical) = THEMES
        .iter()
        .find(|(aliases, _, _)| crate::eq_any_ascii_ci(trimmed, aliases))?;
    ACTIVE_THEME.store(code, Ordering::Relaxed);
    Some(canonical)
}

pub(crate) fn current_theme() -> &'static str {
    match ACTIVE_THEME.load(Ordering::Relaxed) {
        THEME_LIGHT => "light",
        THEME_HIGH_CONTRAST => "high-contrast",
        THEME_MONO => "mono",
        _ => "dark",
    }
}

fn colors_enabled() -> bool {
    ACTIVE_THEME.load(Ordering::Relaxed) != THEME_MONO
        && !std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
}

fn colored(dark: Color, light: Color, hc: Color) -> Style {
    if !colors_enabled() {
        return Style::default();
    }
    let color = match ACTIVE_THEME.load(Ordering::Relaxed) {
        THEME_LIGHT => light,
        THEME_HIGH_CONTRAST => hc,
        _ => dark,
    };
    Style::default().fg(color)
}

pub(crate) fn accent() -> Style {
    colored(Color::Cyan, Color::Blue, Color::LightCyan)
}

/// Selected list row: a reversed bar stays visible under `NO_COLOR`.
pub(crate) fn selected() -> Style {
    accent().add_modifier(Modifier::REVERSED)
}

pub(crate) fn muted() -> Style {
    colored(Color::Gray, Color::DarkGray, Color::White)
}

pub(crate) fn error() -> Style {
    colored(Color::Red, Color::Red, Color::LightRed)
}

pub(crate) fn success() -> Style {
    colored(Color::Green, Color::Green, Color::LightGreen)
}

pub(crate) fn warning() -> Style {
    colored(Color::Yellow, Color::Magenta, Color::LightYellow)
}

pub(crate) fn dim() -> Style {
    Style::default().add_modifier(Modifier::DIM)
}

pub(crate) fn bold() -> Style {
    Style::default().add_modifier(Modifier::BOLD)
}
