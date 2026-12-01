use regex::Regex;
use std::sync::LazyLock;

static SECRET_RES: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    [
        // Private key blocks (including a truncated block with no END line).
        r"(?s)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?(?:-----END [A-Z0-9 ]*PRIVATE KEY-----|\z)",
        // Key/value pairs with optional quotes around the key and the value.
        r#"(?i)(["']?(?:api[_-]?key|apikey|access[_-]?key|secret[_-]?key|client[_-]?secret|token|password|passwd|secret)["']?\s*[:=]\s*)(?:"[^"]*"|'[^']*'|[^\s,}]+)"#,
        r"(?i)(bearer\s+)[A-Za-z0-9\-_.=+/]{8,}",
        r"(?i)(basic\s+)[A-Za-z0-9\-_.=+/]{8,}",
        r"(?i)(token\s+)[A-Za-z0-9\-_.=+/]{8,}",
        r"(?i)(digest\s+)[A-Za-z0-9\-_.=+/]{8,}",
        // URL-embedded credentials: prefix in $1 and trailing @ in $2 survive "$1[REDACTED]$2".
        r"(?i)([A-Za-z][A-Za-z0-9+.-]*://[^/\s:@?#]+:)[^/\s]+(@)",
        r"sk-ant-[A-Za-z0-9\-_]{20,}",
        r"sk-[A-Za-z0-9\-_]{20,}",
        r"gh[pousr]_[A-Za-z0-9_]{30,}",
        r"github_pat_[A-Za-z0-9_]{30,}",
        r"xox[A-Za-z]-[A-Za-z0-9-]{10,}",
        r"AIza[0-9A-Za-z\-_]{20,}",
        r"glpat-[A-Za-z0-9\-_]{20,}",
        r"npm_[A-Za-z0-9]{20,}",
        r"eyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}",
        r"AKIA[0-9A-Z]{16}",
    ]
    .iter()
    .map(|p| Regex::new(p).expect("redaction regex"))
    .collect()
});

static CANDIDATE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[A-Za-z0-9+/_\-]{32,}").expect("redaction candidate regex"));

fn entropy(s: &str) -> f64 {
    let mut counts = [0usize; 128];
    let mut total = 0usize;
    for b in s.bytes() {
        if b < 128 {
            counts[b as usize] += 1;
            total += 1;
        }
    }
    if total == 0 {
        return 0.0;
    }
    counts
        .iter()
        .filter(|c| **c > 0)
        .map(|c| {
            let p = *c as f64 / total as f64;
            -p * p.log2()
        })
        .sum()
}

/// Redact opaque tokens that have no recognizable prefix: high-entropy
/// base64-ish runs mixing case, digits, and symbols.
fn redact_high_entropy(text: &str) -> std::borrow::Cow<'_, str> {
    let mut out: Option<String> = None;
    let mut last = 0usize;
    for m in CANDIDATE_RE.find_iter(text) {
        let s = m.as_str();
        let has_lower = s.bytes().any(|b| b.is_ascii_lowercase());
        let has_upper = s.bytes().any(|b| b.is_ascii_uppercase());
        let has_digit = s.bytes().any(|b| b.is_ascii_digit());
        let categories = usize::from(has_lower) + usize::from(has_upper) + usize::from(has_digit);
        if categories >= 2 && entropy(s) >= 4.3 {
            let buf = out.get_or_insert_with(|| String::with_capacity(text.len()));
            buf.push_str(&text[last..m.start()]);
            buf.push_str("[REDACTED]");
            last = m.end();
        }
    }
    match out {
        Some(mut buf) => {
            buf.push_str(&text[last..]);
            std::borrow::Cow::Owned(buf)
        }
        None => std::borrow::Cow::Borrowed(text),
    }
}

/// Borrowed when clean; allocates only if at least one secret pattern matches.
pub fn redact_cow(text: &str) -> std::borrow::Cow<'_, str> {
    let mut cur = std::borrow::Cow::Borrowed(text);
    for re in SECRET_RES.iter() {
        if let std::borrow::Cow::Owned(next) = re.replace_all(&cur, "$1[REDACTED]$2") {
            cur = std::borrow::Cow::Owned(next);
        }
    }
    match redact_high_entropy(&cur) {
        std::borrow::Cow::Borrowed(_) => cur,
        std::borrow::Cow::Owned(s) => std::borrow::Cow::Owned(s),
    }
}

pub fn redact(text: &str) -> String {
    redact_cow(text).into_owned()
}

const SECRET_KEY_SUBSTRINGS: &[&str] = &[
    "api_key",
    "apikey",
    "api-key",
    "secret",
    "token",
    "password",
    "passwd",
    "private_key",
    "privatekey",
    "credential",
    "authorization",
    "cookie",
    "session",
];

fn is_secret_key(key: &str) -> bool {
    SECRET_KEY_SUBSTRINGS
        .iter()
        .any(|sub| crate::contains_ascii_ci(key, sub))
        // `auth` on its own, not inside a word: `author` is not a secret.
        || key.eq_ignore_ascii_case("auth")
        || crate::starts_with_ascii_ci(key, "auth_")
        || crate::ends_with_ascii_ci(key, "_auth")
}

fn is_secret_entry(key: &str, value: &serde_json::Value) -> bool {
    // `session`/`sessionID` keys hold session *records* in
    // exports; only a scalar value can carry a credential.
    if crate::contains_ascii_ci(key, "session") {
        !matches!(
            value,
            serde_json::Value::Object(_) | serde_json::Value::Array(_)
        )
    } else {
        is_secret_key(key)
    }
}

pub fn redact_value(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::String(s) => serde_json::Value::String(redact(s)),
        serde_json::Value::Array(a) => {
            serde_json::Value::Array(a.iter().map(redact_value).collect())
        }
        serde_json::Value::Object(o) => serde_json::Value::Object(
            o.iter()
                .map(|(k, v)| {
                    if is_secret_entry(k, v) {
                        (k.clone(), serde_json::Value::String("[REDACTED]".into()))
                    } else {
                        (k.clone(), redact_value(v))
                    }
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

/// Redact secrets in place without cloning unaffected objects, arrays, keys, or strings.
pub fn redact_value_in_place(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::String(s) => {
            if let std::borrow::Cow::Owned(next) = redact_cow(s) {
                *s = next;
            }
        }
        serde_json::Value::Array(a) => {
            for item in a {
                redact_value_in_place(item);
            }
        }
        serde_json::Value::Object(o) => {
            for (k, v) in o.iter_mut() {
                if is_secret_entry(k, v) {
                    *v = serde_json::Value::String("[REDACTED]".into());
                } else {
                    redact_value_in_place(v);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redaction_keeps_a_name_that_only_looks_secret() {
        // `author` is not a credential: the old key match wiped it.
        assert_eq!(
            redact_value(&serde_json::json!({"author": "Jane Doe"}))["author"],
            "Jane Doe"
        );
        assert_eq!(
            redact_value(&serde_json::json!({"authorization": "Bearer abc"}))["authorization"],
            "[REDACTED]"
        );
    }

    #[test]
    fn redacts_common_secrets() {
        assert!(redact("Bearer abc.def-123").contains("[REDACTED]"));
        assert!(redact("api_key=supersecret").contains("[REDACTED]"));
        assert_eq!(redact("hello world"), "hello world");
    }

    #[test]
    fn redacts_a_full_private_key_block() {
        let pem = "\x2d----BEGIN RSA PRIVATE KEY-----\nMIIEowIBAAKCAQEA1234567890abcdef\nabcdef==\n\x2d----END RSA PRIVATE KEY-----\n";
        let out = redact(pem);
        assert!(out.contains("[REDACTED]"));
        assert!(!out.contains("MIIEowIBAAKCAQEA"), "{out}");
        assert!(!out.contains("-----END RSA PRIVATE KEY-----"), "{out}");
    }

    #[test]
    fn redacts_quoted_values_and_prefixed_tokens() {
        assert!(!redact(r#"{"api_key": "abcd1234"}"#).contains("abcd1234"));
        assert!(!redact(r#"api-key: 'abcd1234'"#).contains("abcd1234"));
        for token in [
            "xoxb-1234567890-abcdefghij",
            "AIzaSyD1234567890abcdefghijklmnopqrstuv",
            "glpat-abcdefghij1234567890",
            "npm_abcdefghijklmnopqrstuvwxyz0123456789",
        ] {
            assert!(redact(token).contains("[REDACTED]"), "{token}");
        }
        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U";
        assert!(!redact(jwt).contains("dozjgNry"));
    }

    #[test]
    fn redacts_high_entropy_blobs_only() {
        let blob = "Qm9ndXMgdG9rZW4gMTIzNDU2Nzg5MGFiY2RlZmdoaWo";
        assert!(redact(blob).contains("[REDACTED]"));
        assert!(matches!(
            redact_cow("src/components/session_transcript_panel.rs"),
            std::borrow::Cow::Borrowed(_)
        ));
        assert_eq!(
            redact("src/components/session_transcript_panel.rs"),
            "src/components/session_transcript_panel.rs"
        );
    }

    #[test]
    fn redact_value_in_place_matches_redact_value() {
        let orig = serde_json::json!({
            "author": "Jane Doe",
            "authorization": "Bearer abc",
            "session": {"id": "ses_1", "token": "secret123"},
            "sessionToken": "tok_xyz",
            "nested": [
                "clean string",
                "api_key=supersecret",
                42,
                true,
                null
            ]
        });
        let expected = redact_value(&orig);
        let mut actual = orig;
        redact_value_in_place(&mut actual);
        assert_eq!(actual, expected);
    }
}
