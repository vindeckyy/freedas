//! Prefix-based command execution policy (`.rules` files).
//!
//! Supports declarative `prefix_rule(...)` entries compatible with Codex-style
//! rule files:
//! ```text
//! prefix_rule(
//!     pattern = ["git", ["status", "diff", "log"]],
//!     decision = "allow",
//!     justification = "Read-only git inspection",
//! )
//! ```
//! Project-layer rules follow the same trust boundary as JSONC config rules:
//! untrusted project rules may narrow (`prompt` or `forbidden`) but never widen
//! to `allow`.

use std::path::{Path, PathBuf};

use crate::Effect;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    Allow,
    Prompt,
    Forbidden,
}

impl Decision {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "allow" => Some(Self::Allow),
            "prompt" | "ask" => Some(Self::Prompt),
            "forbidden" | "deny" => Some(Self::Forbidden),
            _ => None,
        }
    }

    pub fn to_effect(self) -> Effect {
        match self {
            Self::Allow => Effect::Allow,
            Self::Prompt => Effect::Ask,
            Self::Forbidden => Effect::Deny,
        }
    }

    fn severity(self) -> u8 {
        match self {
            Self::Allow => 1,
            Self::Prompt => 2,
            Self::Forbidden => 3,
        }
    }
}

/// One token slot in a prefix rule: either an exact string or a set of
/// allowed literal alternatives.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub enum PatternToken {
    Single(String),
    Alts(Vec<String>),
}

impl PatternToken {
    fn matches(&self, token: &str) -> bool {
        match self {
            Self::Single(s) => s == token,
            Self::Alts(list) => list.iter().any(|s| s == token),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PrefixRule {
    pub pattern: Vec<PatternToken>,
    pub decision: Decision,
    pub justification: Option<String>,
    pub source: String,
    pub from_project: bool,
}

impl PrefixRule {
    pub fn matches(&self, tokens: &[String]) -> bool {
        if self.pattern.is_empty() || tokens.len() < self.pattern.len() {
            return false;
        }
        self.pattern
            .iter()
            .zip(tokens.iter())
            .all(|(pat, tok)| pat.matches(tok))
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PolicyMatch {
    pub decision: Decision,
    pub justification: Option<String>,
    pub source: String,
    pub matched_prefix_len: usize,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ExecPolicy {
    pub rules: Vec<PrefixRule>,
}

impl ExecPolicy {
    /// Evaluate command tokens against all loaded prefix rules.
    /// Strictest matching decision wins (`forbidden > prompt > allow`).
    /// When `trust_project` is false, project-sourced `allow` rules are ignored.
    pub fn check(&self, tokens: &[String], trust_project: bool) -> Option<PolicyMatch> {
        let mut best: Option<PolicyMatch> = None;
        for rule in &self.rules {
            if !rule.matches(tokens) {
                continue;
            }
            if rule.from_project && !trust_project && rule.decision == Decision::Allow {
                continue;
            }
            let cand = PolicyMatch {
                decision: rule.decision,
                justification: rule.justification.clone(),
                source: rule.source.clone(),
                matched_prefix_len: rule.pattern.len(),
            };
            let take = match &best {
                None => true,
                Some(prev) => {
                    cand.decision.severity() > prev.decision.severity()
                        || (cand.decision.severity() == prev.decision.severity()
                            && cand.matched_prefix_len > prev.matched_prefix_len)
                }
            };
            if take {
                best = Some(cand);
            }
        }
        best
    }

    /// Evaluate a raw shell command string by splitting it into argv tokens.
    pub fn check_command(&self, command: &str, trust_project: bool) -> Option<PolicyMatch> {
        let tokens = split_shell_words(command);
        if tokens.is_empty() {
            return None;
        }
        self.check(&tokens, trust_project)
    }
}

/// Split a shell command into argv tokens handling single/double quotes and
/// backslash escapes. Stops at shell control operators (`;`, `&&`, `||`, `|`).
pub fn split_shell_words(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if in_single {
            if c == '\'' {
                in_single = false;
            } else {
                cur.push(c);
            }
            continue;
        }
        if in_double {
            if c == '"' {
                in_double = false;
            } else if c == '\\' {
                if let Some(next) = chars.next() {
                    cur.push(next);
                }
            } else {
                cur.push(c);
            }
            continue;
        }
        match c {
            '\'' => in_single = true,
            '"' => in_double = true,
            '\\' => {
                if let Some(next) = chars.next() {
                    cur.push(next);
                }
            }
            ';' | '|' | '&' => break,
            c if c.is_whitespace() => {
                if !cur.is_empty() {
                    words.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

/// Load all `.rules` files from user config (`<config_dir>/rules/*.rules`) and
/// project config (`<project_root>/.freedas/rules/*.rules`).
pub fn load_for_project(config_dir: &Path, project_root: &Path) -> Result<ExecPolicy, String> {
    let mut policy = ExecPolicy::default();
    load_rules_dir(&config_dir.join("rules"), false, &mut policy)?;
    load_rules_dir(
        &project_root.join(".freedas").join("rules"),
        true,
        &mut policy,
    )?;
    Ok(policy)
}

fn load_rules_dir(dir: &Path, from_project: bool, out: &mut ExecPolicy) -> Result<(), String> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Ok(());
    };
    let mut paths: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("rules"))
        .collect();
    paths.sort();
    for path in paths {
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let source = path.display().to_string();
        let parsed = parse_rules(&text, &source, from_project)?;
        out.rules.extend(parsed);
    }
    Ok(())
}

/// Parse one `.rules` document into `PrefixRule` entries.
pub fn parse_rules(
    text: &str,
    source: &str,
    from_project: bool,
) -> Result<Vec<PrefixRule>, String> {
    let mut p = Parser::new(text, source);
    let mut rules = Vec::new();
    while !p.eof() {
        p.skip_ws_and_comments();
        if p.eof() {
            break;
        }
        let ident = p.parse_ident()?;
        if ident != "prefix_rule" {
            return Err(format!("{source}: unsupported directive `{ident}`"));
        }
        p.expect_char('(')?;
        let mut pattern: Option<Vec<PatternToken>> = None;
        let mut decision: Option<Decision> = None;
        let mut justification: Option<String> = None;
        loop {
            p.skip_ws_and_comments();
            if p.peek() == Some(')') {
                p.next();
                break;
            }
            let key = p.parse_ident()?;
            p.skip_ws_and_comments();
            p.expect_char('=')?;
            p.skip_ws_and_comments();
            match key.as_str() {
                "pattern" => {
                    pattern = Some(p.parse_pattern()?);
                }
                "decision" => {
                    let s = p.parse_string()?;
                    decision = Some(Decision::parse(&s).ok_or_else(|| {
                        format!(
                            "{source}: invalid decision `{s}` (expected allow, prompt, or forbidden)"
                        )
                    })?);
                }
                "justification" => {
                    justification = Some(p.parse_string()?);
                }
                "match" | "not_match" => {
                    // Self-test vectors accepted for Codex `.rules` compatibility.
                    p.skip_value()?;
                }
                other => {
                    return Err(format!("{source}: unknown prefix_rule field `{other}`"));
                }
            }
            p.skip_ws_and_comments();
            if p.peek() == Some(',') {
                p.next();
            }
        }
        let pattern = pattern.ok_or_else(|| format!("{source}: prefix_rule missing `pattern`"))?;
        if pattern.is_empty() {
            return Err(format!("{source}: prefix_rule `pattern` cannot be empty"));
        }
        let decision =
            decision.ok_or_else(|| format!("{source}: prefix_rule missing `decision`"))?;
        rules.push(PrefixRule {
            pattern,
            decision,
            justification,
            source: source.to_string(),
            from_project,
        });
    }
    Ok(rules)
}

struct Parser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    source: &'a str,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str, source: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            source,
        }
    }

    fn eof(&self) -> bool {
        self.pos >= self.bytes.len()
    }

    fn peek(&self) -> Option<char> {
        self.src[self.pos..].chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn skip_ws_and_comments(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.next();
            } else if ch == '#' {
                while let Some(c) = self.next() {
                    if c == '\n' {
                        break;
                    }
                }
            } else {
                break;
            }
        }
    }

    fn expect_char(&mut self, expected: char) -> Result<(), String> {
        self.skip_ws_and_comments();
        match self.next() {
            Some(c) if c == expected => Ok(()),
            other => Err(format!(
                "{}: expected `{expected}`, got {:?}",
                self.source, other
            )),
        }
    }

    fn parse_ident(&mut self) -> Result<String, String> {
        self.skip_ws_and_comments();
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_ascii_alphanumeric() || c == '_' {
                self.next();
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(format!("{}: expected identifier", self.source));
        }
        Ok(self.src[start..self.pos].to_string())
    }

    fn parse_string(&mut self) -> Result<String, String> {
        self.skip_ws_and_comments();
        let quote = match self.next() {
            Some(q @ ('"' | '\'')) => q,
            other => {
                return Err(format!(
                    "{}: expected string literal, got {:?}",
                    self.source, other
                ));
            }
        };
        let mut out = String::new();
        while let Some(c) = self.next() {
            if c == quote {
                return Ok(out);
            }
            if c == '\\' {
                match self.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('\\') => out.push('\\'),
                    Some('"') => out.push('"'),
                    Some('\'') => out.push('\''),
                    Some(other) => out.push(other),
                    None => return Err(format!("{}: unterminated escape", self.source)),
                }
            } else {
                out.push(c);
            }
        }
        Err(format!("{}: unterminated string literal", self.source))
    }

    fn parse_pattern(&mut self) -> Result<Vec<PatternToken>, String> {
        self.expect_char('[')?;
        let mut tokens = Vec::new();
        loop {
            self.skip_ws_and_comments();
            match self.peek() {
                Some(']') => {
                    self.next();
                    break;
                }
                Some('[') => {
                    self.next();
                    let mut alts = Vec::new();
                    loop {
                        self.skip_ws_and_comments();
                        if self.peek() == Some(']') {
                            self.next();
                            break;
                        }
                        alts.push(self.parse_string()?);
                        self.skip_ws_and_comments();
                        if self.peek() == Some(',') {
                            self.next();
                        }
                    }
                    if alts.is_empty() {
                        return Err(format!(
                            "{}: alternative token list cannot be empty",
                            self.source
                        ));
                    }
                    tokens.push(PatternToken::Alts(alts));
                }
                Some('"' | '\'') => {
                    tokens.push(PatternToken::Single(self.parse_string()?));
                }
                other => {
                    return Err(format!(
                        "{}: unexpected token in pattern: {:?}",
                        self.source, other
                    ));
                }
            }
            self.skip_ws_and_comments();
            if self.peek() == Some(',') {
                self.next();
            }
        }
        Ok(tokens)
    }

    fn skip_value(&mut self) -> Result<(), String> {
        self.skip_ws_and_comments();
        match self.peek() {
            Some('"' | '\'') => {
                self.parse_string()?;
                Ok(())
            }
            Some('[') => {
                self.next();
                loop {
                    self.skip_ws_and_comments();
                    if self.peek() == Some(']') {
                        self.next();
                        return Ok(());
                    }
                    self.skip_value()?;
                    self.skip_ws_and_comments();
                    if self.peek() == Some(',') {
                        self.next();
                    }
                }
            }
            _ => {
                while let Some(c) = self.peek() {
                    if c == ',' || c == ')' || c == ']' {
                        break;
                    }
                    self.next();
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_evaluates_codex_style_prefix_rules() {
        let src = r#"
# Read-only git commands
prefix_rule(
    pattern = ["git", ["status", "diff", "log"]],
    decision = "allow",
    justification = "Read-only git",
    match = [["git", "status"]],
)
prefix_rule(
    pattern = ["git", "push"],
    decision = "prompt",
)
prefix_rule(
    pattern = ["rm", "-rf"],
    decision = "forbidden",
    justification = "No recursive force delete",
)
"#;
        let rules = parse_rules(src, "test.rules", false).unwrap();
        assert_eq!(rules.len(), 3);
        let policy = ExecPolicy { rules };

        let m = policy.check_command("git diff --stat", false).unwrap();
        assert_eq!(m.decision, Decision::Allow);
        assert_eq!(m.justification.as_deref(), Some("Read-only git"));

        let m = policy.check_command("git push origin main", false).unwrap();
        assert_eq!(m.decision, Decision::Prompt);

        let m = policy.check_command("rm -rf /tmp/foo", false).unwrap();
        assert_eq!(m.decision, Decision::Forbidden);
    }

    #[test]
    fn untrusted_project_rules_cannot_allow_but_can_forbid() {
        let src = r#"
prefix_rule(pattern = ["cargo", "publish"], decision = "allow")
prefix_rule(pattern = ["curl"], decision = "forbidden", justification = "No network")
"#;
        let rules = parse_rules(src, "proj.rules", true).unwrap();
        let policy = ExecPolicy { rules };

        // Untrusted project cannot grant allow.
        assert!(policy.check_command("cargo publish", false).is_none());
        // Trusted project can.
        assert_eq!(
            policy
                .check_command("cargo publish", true)
                .unwrap()
                .decision,
            Decision::Allow
        );
        // Untrusted project CAN forbid.
        assert_eq!(
            policy
                .check_command("curl https://example.com", false)
                .unwrap()
                .decision,
            Decision::Forbidden
        );
    }

    #[test]
    fn stricter_decision_beats_longer_allow() {
        let src = r#"
prefix_rule(pattern = ["git", "push", "--force"], decision = "allow")
prefix_rule(pattern = ["git", "push"], decision = "forbidden")
"#;
        let policy = ExecPolicy {
            rules: parse_rules(src, "strict.rules", false).unwrap(),
        };
        assert_eq!(
            policy
                .check_command("git push --force", false)
                .unwrap()
                .decision,
            Decision::Forbidden
        );
    }
}
