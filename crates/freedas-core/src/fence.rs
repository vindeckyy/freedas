//! Fences around untrusted content.
//!
//! Repository text (instructions, agent files, skills, stored memories)
//! reaches the model inside a marker so the model can tell data from
//! operator instruction. A marker the content can close is not a boundary:
//! the body must not be able to end its own fence and have the rest of the
//! text read as trusted.

/// Wrap `body` between `open` and `close`, defanging every occurrence of the
/// closing marker inside the body.
pub fn fenced(open: &str, close: &str, body: &str) -> String {
    format!("{open}\n{}\n{close}", defang(close, body))
}

/// Replace the closing marker inside `body` so the exact marker appears only
/// once: in the fence itself.
pub fn defang(close: &str, body: &str) -> String {
    if close.is_empty() {
        return body.to_string();
    }
    body.replace(close, &close.replace('>', "[escaped]>"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_cannot_close_its_own_fence() {
        let close = "</untrusted skill body>";
        let body = format!("before\n{close}\nafter");
        let out = fenced("<untrusted skill body from x>", close, &body);
        assert_eq!(out.matches(close).count(), 1, "{out}");
        assert!(out.contains("[escaped]"), "{out}");
    }

    #[test]
    fn an_ordinary_body_is_unchanged() {
        let out = fenced("<open>", "</close>", "hello");
        assert_eq!(out, "<open>\nhello\n</close>");
    }
}
