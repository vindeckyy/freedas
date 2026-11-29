//! Web UI: static SPA served by freedas-server, plus shared route types.
//!
//! The plan calls for a Leptos WASM app; this is a zero-build static app
//! against the same JSON/SSE API with identical routes and behavior.

pub const APP_NAME: &str = "Freedas Web";

pub const ROUTES: &[&str] = &[
    "/",
    "/session/:id",
    "/new",
    "/settings",
    "/models",
    "/agents",
    "/skills",
    "/mcp",
    "/plugins",
    "/memory",
    "/usage",
    "/reviews",
    "/sandboxes",
    "/workspaces",
    "/relay",
];

pub const INDEX_HTML: &str = include_str!("../assets/index.html");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_cover_parity_surface() {
        for route in ROUTES {
            assert!(route.starts_with('/'), "{route}");
        }
        assert!(ROUTES.contains(&"/usage"));
        assert!(ROUTES.contains(&"/reviews"));
    }

    #[test]
    fn spa_follows_design_and_antislop_rules() {
        // Palette tokens (dark default + light theme)
        for token in [
            "#0f1110", "#e7e4dd", "#9aa096", "#2b302c", "#8fbf8a", "#f5f3ee", "#fffefb", "#23241f",
            "#3f7a44",
        ] {
            assert!(INDEX_HTML.contains(token), "missing design token {token}");
        }
        // Accessibility & motion rules
        assert!(INDEX_HTML.contains("prefers-reduced-motion: reduce"));
        assert!(INDEX_HTML.contains(":focus-visible"));
        assert!(INDEX_HTML.contains("cursor: pointer"));
        // Parity widgets
        for id in [
            "diff-panel",
            "diff-scope",
            "model-select",
            "variant-select",
            "perm-prefix",
            "question-dialog",
            "theme-toggle",
        ] {
            assert!(INDEX_HTML.contains(id), "missing widget id {id}");
        }
        // Strict antislop check
        assert!(!INDEX_HTML.contains('\u{2014}'), "em dash forbidden");
        assert!(!INDEX_HTML.contains("linear-gradient"));
        assert!(!INDEX_HTML.contains("radial-gradient"));
        assert!(!INDEX_HTML.contains("backdrop-filter"));
        assert!(!INDEX_HTML.contains("999px"));
    }
}
