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
pub const INDEX_HTML_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/index.html.gz"));

/// Return the pre-compressed gzip payload for `index.html`.
pub fn index_html_gz() -> &'static [u8] {
    INDEX_HTML_GZ
}

/// Decompress the embedded gzip SPA HTML on demand for non-gzip clients.
pub fn index_html_decompressed() -> String {
    use std::io::Read;
    let mut decoder = flate2::read::GzDecoder::new(INDEX_HTML_GZ);
    let mut out = String::new();
    decoder
        .read_to_string(&mut out)
        .expect("embedded index.html.gz is valid gzipped UTF-8");
    out
}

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

    #[test]
    fn spa_p1_p2_behaviors_work_under_node_dom_stub() {
        let Ok(which) = std::process::Command::new("which").arg("node").output() else {
            return;
        };
        if !which.status.success() {
            return;
        }
        let script = INDEX_HTML
            .split("<script>")
            .nth(1)
            .and_then(|s| s.split("</script>").next())
            .expect("inline script in INDEX_HTML");

        let harness = r##"
const assert = (cond, msg) => { if (!cond) throw new Error(msg); };
const storage = new Map();
const elements = new Map();
let activeId = null;

function makeElement(id) {
  const listeners = new Map();
  const children = [];
  const state = {
    id,
    textContent: "",
    innerHTML: "",
    value: "",
    hidden: id === "diff-panel" || id === "live",
    disabled: false,
    open: false,
    checked: false,
    scrollTop: 0,
    scrollHeight: 0,
    clientHeight: 0,
    options: [],
    className: "",
    submitted: 0,
  };
  const base = {
    dataset: {},
    style: {},
    classList: { add() {}, remove() {}, toggle() {}, contains: () => false },
    addEventListener(type, fn) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
    },
    dispatchEvent(type, ev = {}) {
      for (const fn of listeners.get(type) || []) fn(ev);
    },
    append(...nodes) {
      for (const n of nodes) if (n) children.push(n);
    },
    appendChild(n) {
      if (n) children.push(n);
      return n;
    },
    remove() {},
    replaceChildren(...nodes) {
      children.length = 0;
      for (const n of nodes) if (n) children.push(n);
      state.options = children;
    },
    setAttribute() {},
    removeAttribute() {},
    querySelectorAll: () => [],
    closest: () => null,
    focus() { activeId = state.id; },
    blur() {},
    click() {},
    requestSubmit() { state.submitted = (state.submitted || 0) + 1; },
    showModal() { state.open = true; },
    close() { state.open = false; },
    get children() { return children; },
    get childNodes() { return children; },
  };
  return new Proxy(base, {
    get(target, prop) {
      if (prop in target) return target[prop];
      if (prop in state) return state[prop];
      return () => undefined;
    },
    set(target, prop, value) {
      state[prop] = value;
      return true;
    },
  });
}

function element(id) {
  if (!elements.has(id)) elements.set(id, makeElement(id));
  return elements.get(id);
}

let createdCounter = 0;
globalThis.document = {
  getElementById: element,
  createElement: (tag) => makeElement(tag + "_" + (++createdCounter)),
  querySelectorAll: () => [],
  addEventListener() {},
  title: "",
  body: makeElement("body"),
  documentElement: makeElement("html"),
};
globalThis.localStorage = {
  getItem: (k) => (storage.has(k) ? storage.get(k) : null),
  setItem: (k, v) => storage.set(k, String(v)),
  removeItem: (k) => storage.delete(k),
};
globalThis.location = { hash: "#/", pathname: "/" };
globalThis.window = {
  addEventListener() {},
  removeEventListener() {},
  location: globalThis.location,
  localStorage: globalThis.localStorage,
};

const apiCalls = [];
globalThis.fetch = async (url, options = {}) => {
  apiCalls.push({ url: String(url), method: options.method || "GET", body: options.body });
  if (String(url).includes("/diff")) {
    return {
      ok: true, status: 200, headers: { get: () => "application/json" },
      json: async () => ({ files: [], untracked: [], diff: "", source: "working_tree" }),
    };
  }
  return {
    ok: true, status: 200, headers: { get: () => "application/json" },
    json: async () => ({ ok: true }),
  };
};
let source = null;
globalThis.EventSource = class {
  constructor(url) { this.url = url; source = this; }
  close() {}
};

function runSpa() {
  new Function(`${SPA_SCRIPT}
    globalThis.__testSpa = {
      state, connect, loadDiff, submitPrompt, route, PAGES,
      syncComposerModelForSession, renderToolPart, loadSessionModels
    };`)();
  return globalThis.__testSpa;
}

(async () => {
  let nowMs = 10000;
  Date.now = () => nowMs;

  const spa = runSpa();
  spa.state.hasEvents = true;
  spa.state.models = [
    { id: "gpt-4o", full_id: "openai/gpt-4o", configured: true, variants: ["high"] },
    { id: "claude-sonnet-4", full_id: "anthropic/claude-sonnet-4", configured: true, variants: [] },
  ];
  spa.state.current = "ses_1";
  spa.state.sessions = [{ id: "ses_1", title: "One", agent: "build", status: "idle" }];
  spa.connect();

  // 1. Permission modal: focus safely, 300ms keypress guard, a=once, A=always.
  await source.onmessage({
    data: JSON.stringify({
      type: "permission.asked",
      sessionID: "ses_1",
      permissionID: "perm_guard",
      action: "bash",
      resource: "cargo test",
    }),
  });
  assert(activeId === "perm-dialog", "expected focus on perm-dialog, got " + activeId);
  let blockedPrevented = false;
  element("perm-dialog").dispatchEvent("keydown", {
    key: "a",
    preventDefault() { blockedPrevented = true; },
  });
  assert(blockedPrevented, "expected keypress guard within 300ms to prevent default");
  assert(!apiCalls.some((c) => c.url.includes("perm_guard")), "expected no API call during 300ms guard");

  const flush = async () => {
    for (let i = 0; i < 8; i++) await Promise.resolve();
  };

  nowMs += 350;
  element("perm-dialog").dispatchEvent("keydown", { key: "a", preventDefault() {} });
  await flush();
  const onceCall = apiCalls.find((c) => c.url.includes("perm_guard"));
  assert(onceCall && JSON.parse(onceCall.body).response === "once", "expected 'a' to send 'once'");

  await source.onmessage({
    data: JSON.stringify({
      type: "permission.asked",
      sessionID: "ses_1",
      permissionID: "perm_always_test",
      action: "bash",
      resource: "git status",
    }),
  });
  nowMs += 350;
  element("perm-dialog").dispatchEvent("keydown", { key: "A", preventDefault() {} });
  await flush();
  const alwaysCall = apiCalls.find((c) => c.url.includes("perm_always_test"));
  assert(alwaysCall && JSON.parse(alwaysCall.body).response === "always", "expected 'A' to send 'always'");

  // 2. IME Enter guard on #prompt.
  element("prompt").dispatchEvent("keydown", {
    key: "Enter", shiftKey: false, isComposing: true, preventDefault() {},
  });
  assert(!element("composer").submitted, "IME composing Enter must not submit");
  element("prompt").dispatchEvent("keydown", {
    key: "Enter", shiftKey: false, isComposing: false, preventDefault() {},
  });
  assert(element("composer").submitted === 1, "plain Enter must submit");

  // 3. loadDiff moves focus into #diff-panel on open, preserves focus on refresh.
  element("diff-panel").hidden = true;
  await spa.loadDiff();
  assert(activeId === "close-diff", "expected focus to move into diff-panel, got " + activeId);
  activeId = "diff-scope";
  await spa.loadDiff();
  assert(activeId === "diff-scope", "expected refresh not to steal focus, got " + activeId);

  // 4. message.part.delta respects manual scroll-up vs near-bottom.
  const t = element("transcript");
  t.scrollHeight = 1000;
  t.clientHeight = 300;
  t.scrollTop = 200; // user scrolled up (distance 500 > 48)
  await source.onmessage({
    data: JSON.stringify({ type: "message.part.delta", sessionID: "ses_1", text: "chunk1" }),
  });
  assert(t.scrollTop === 200, "manual scroll-up must not be yanked, got " + t.scrollTop);
  t.scrollTop = 690; // near bottom (distance 10 <= 48)
  await source.onmessage({
    data: JSON.stringify({ type: "message.part.delta", sessionID: "ses_1", text: "chunk2" }),
  });
  assert(t.scrollTop === 1000, "near-bottom must auto-scroll, got " + t.scrollTop);

  // 5. /model <id> updates #model-select and persists to localStorage.
  await spa.submitPrompt("/model openai/gpt-4o");
  assert(element("model-select").value === "openai/gpt-4o", "expected /model arg to select model");
  const persisted = JSON.parse(storage.get("freedas.sessionModels"));
  assert(persisted.ses_1.model === "openai/gpt-4o", "expected sessionModels persisted in localStorage");

  // 6. route() updates #model-select even when id === state.current (Use in session from /models).
  spa.state.sessionModels.ses_1 = { model: "anthropic/claude-sonnet-4", variant: "" };
  globalThis.location.hash = "#/session/ses_1";
  await spa.route();
  assert(element("model-select").value === "anthropic/claude-sonnet-4", "route() must sync model-select even when id === state.current");

  // 7. Reloading SPA restores sessionModels from localStorage.
  const reloaded = runSpa();
  assert(reloaded.state.sessionModels.ses_1.model === "openai/gpt-4o", "expected sessionModels restored across reload");

  // 8. Tool part renders clean summary header instead of [object Object] / raw JSON blob.
  const toolDetails = spa.renderToolPart({
    calls: [{ id: "call_1", name: "read", arguments: JSON.stringify({ path: "src/main.rs" }) }],
  });
  const summaryNode = toolDetails.children[0];
  assert(summaryNode.textContent.includes("read") && summaryNode.textContent.includes("src/main.rs"), "unexpected tool summary: " + summaryNode.textContent);
  assert(!summaryNode.textContent.includes("[object Object]"), "summary must never show [object Object]");
})().catch((err) => {
  console.error(err);
  process.exit(1);
});
"##;
        let full_js = format!(
            "const SPA_SCRIPT = {};\n{}",
            serde_json::to_string(script).unwrap(),
            harness
        );
        let mut child = std::process::Command::new("node")
            .arg("--input-type=module")
            .arg("-")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .expect("spawn node");
        {
            use std::io::Write;
            child
                .stdin
                .as_mut()
                .unwrap()
                .write_all(full_js.as_bytes())
                .unwrap();
        }
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success(),
            "SPA behavioral test failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn compressed_index_html_round_trips_and_saves_bytes() {
        assert!(
            INDEX_HTML_GZ.len() * 2 < INDEX_HTML.len(),
            "expected gzipped SPA ({}) to be under half of raw ({})",
            INDEX_HTML_GZ.len(),
            INDEX_HTML.len()
        );
        assert_eq!(index_html_gz(), INDEX_HTML_GZ);
        assert_eq!(index_html_decompressed(), INDEX_HTML);
    }
}
