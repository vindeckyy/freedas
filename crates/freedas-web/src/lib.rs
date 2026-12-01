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

#[cfg(test)]
pub const INDEX_HTML: &str = include_str!("../assets/index.html");
pub const INDEX_HTML_GZ: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/index.html.gz"));
/// Precomputed base64 SHA-256 digest of the inline `<style>` block in `index.html`.
pub const INDEX_HTML_STYLE_SHA256_B64: &str =
    include_str!(concat!(env!("OUT_DIR"), "/style_sha256_b64.txt"));
/// Precomputed base64 SHA-256 digest of the inline `<script>` block in `index.html`.
pub const INDEX_HTML_SCRIPT_SHA256_B64: &str =
    include_str!(concat!(env!("OUT_DIR"), "/script_sha256_b64.txt"));
/// Precomputed CSP hash source (`'sha256-...'`) for the inline `<style>` block.
pub const INDEX_HTML_STYLE_CSP: &str = concat!(
    "'sha256-",
    include_str!(concat!(env!("OUT_DIR"), "/style_sha256_b64.txt")),
    "'"
);
/// Precomputed CSP hash source (`'sha256-...'`) for the inline `<script>` block.
pub const INDEX_HTML_SCRIPT_CSP: &str = concat!(
    "'sha256-",
    include_str!(concat!(env!("OUT_DIR"), "/script_sha256_b64.txt")),
    "'"
);

/// Return the pre-compressed gzip payload for `index.html`.
pub fn index_html_gz() -> &'static [u8] {
    INDEX_HTML_GZ
}

/// Decompress the embedded gzip SPA HTML once and cache it for non-gzip clients.
pub fn index_html_decompressed() -> &'static str {
    static CACHE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            use std::io::Read;
            let mut decoder = flate2::read::GzDecoder::new(INDEX_HTML_GZ);
            let mut out = String::new();
            decoder
                .read_to_string(&mut out)
                .expect("embedded index.html.gz is valid gzipped UTF-8");
            out
        })
        .as_str()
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
        assert!(INDEX_HTML.contains("@media (pointer: coarse)"));
        assert!(INDEX_HTML.contains("min-height: 44px"));
        assert!(INDEX_HTML.contains(":focus-visible"));
        assert!(INDEX_HTML.contains("cursor: pointer"));
        assert_eq!(
            INDEX_HTML.matches("<main").count(),
            1,
            "expected exactly one <main> landmark in DOM"
        );
        assert_eq!(
            INDEX_HTML.matches("</main>").count(),
            1,
            "expected exactly one </main> closing tag"
        );
        assert!(
            INDEX_HTML.contains("Skip to main content"),
            "missing skip link"
        );
        // Parity widgets
        for id in [
            "diff-panel",
            "diff-scope",
            "copy-diff",
            "model-select",
            "variant-select",
            "perm-prefix",
            "question-dialog",
            "auth-dialog",
            "auth-token-input",
            "slash-hints",
            "theme-toggle",
            "compact-session",
            "fork-session",
            "rename-session",
            "export-session",
            "archive-session",
            "delete-session",
            "show-archived",
            "rename-dialog",
            "delete-dialog",
            "export-dialog",
            "attach-image",
            "image-chips",
            "image-input",
            "mode-default",
            "mode-plan",
            "plan-bar",
            "plan-implement",
            "plan-clear-implement",
            "plan-stay",
        ] {
            assert!(INDEX_HTML.contains(id), "missing widget id {id}");
        }
        assert!(INDEX_HTML.contains("sessionStorage"));
        assert!(INDEX_HTML.contains("refreshAll"));
        assert!(INDEX_HTML.contains("100dvh"));
        assert!(INDEX_HTML.contains("--control-line"));
        assert!(INDEX_HTML.contains("overflow-x: auto"));
        assert!(INDEX_HTML.contains("/session/usage?limit=40"));
        assert!(INDEX_HTML.contains("/stats/quota"));
        assert!(!INDEX_HTML.contains("has no day-bucketed usage endpoint"));
        assert!(INDEX_HTML.contains("white-space: nowrap"));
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

        let harness = r###"
const assert = (cond, msg) => { if (!cond) throw new Error(msg); };
const storage = new Map();
const sessionMap = new Map();
const elements = new Map();
const docListeners = new Map();
const winListeners = new Map();
let activeId = null;

function makeElement(id) {
  const listeners = new Map();
  const children = [];
  const attrs = new Map();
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
    selectionStart: null,
    selectionEnd: null,
  };
  const base = {
    dataset: {},
    style: {},
    classList: { add() {}, remove() {}, toggle() {}, contains: () => false },
    __resetListeners() { listeners.clear(); },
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
    setAttribute(k, v) { attrs.set(k, String(v)); },
    getAttribute(k) { return attrs.has(k) ? attrs.get(k) : null; },
    removeAttribute(k) { attrs.delete(k); },
    setSelectionRange(a, b) { state.selectionStart = a; state.selectionEnd = b; },
    select() {},
    contains: (node) => Boolean(node && (node === base || children.includes(node))),
    querySelector(sel) {
      for (const c of children) {
        if (!c || typeof c !== "object") continue;
        if (sel.startsWith(".") && c.className && String(c.className).split(/\s+/).includes(sel.slice(1))) return c;
        if (sel.startsWith("#") && (c.id === sel.slice(1) || c.getAttribute?.("id") === sel.slice(1))) return c;
        const hit = c.querySelector?.(sel);
        if (hit) return hit;
      }
      return null;
    },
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
  const proxy = new Proxy(base, {
    get(target, prop) {
      if (prop in target) return target[prop];
      if (prop in state) return state[prop];
      return () => undefined;
    },
    set(target, prop, value) {
      if (prop in target) {
        target[prop] = value;
      } else {
        state[prop] = value;
      }
      return true;
    },
  });
  return proxy;
}

function element(id) {
  if (!elements.has(id)) elements.set(id, makeElement(id));
  return elements.get(id);
}

let createdCounter = 0;
globalThis.document = {
  getElementById: element,
  createElement: (tag) => makeElement(tag + "_" + (++createdCounter)),
  createElementNS: (_ns, tag) => makeElement(tag + "_" + (++createdCounter)),
  querySelectorAll: () => [],
  addEventListener(type, fn) {
    if (!docListeners.has(type)) docListeners.set(type, []);
    docListeners.get(type).push(fn);
  },
  dispatchEvent(type, ev = {}) {
    for (const fn of docListeners.get(type) || []) fn(ev);
  },
  get activeElement() { return activeId ? element(activeId) : null; },
  title: "",
  body: makeElement("body"),
  documentElement: makeElement("html"),
};
globalThis.localStorage = {
  getItem: (k) => (storage.has(k) ? storage.get(k) : null),
  setItem: (k, v) => storage.set(k, String(v)),
  removeItem: (k) => storage.delete(k),
};
globalThis.sessionStorage = {
  getItem: (k) => (sessionMap.has(k) ? sessionMap.get(k) : null),
  setItem: (k, v) => sessionMap.set(k, String(v)),
  removeItem: (k) => sessionMap.delete(k),
};
globalThis.location = { hash: "#/", pathname: "/" };
globalThis.window = {
  addEventListener(type, fn) {
    if (!winListeners.has(type)) winListeners.set(type, []);
    winListeners.get(type).push(fn);
  },
  removeEventListener() {},
  dispatchEvent(type, ev = {}) {
    for (const fn of winListeners.get(type) || []) fn(ev);
  },
  location: globalThis.location,
  localStorage: globalThis.localStorage,
  sessionStorage: globalThis.sessionStorage,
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
  docListeners.clear();
  winListeners.clear();
  for (const node of elements.values()) node.__resetListeners?.();
  new Function(`${SPA_SCRIPT}
    globalThis.__testSpa = {
      state, connect, closeEventStream, probeEvents, loadDiff, closeDiff, submitPrompt, route, PAGES,
      syncComposerModelForSession, renderToolPart, renderToolResultPart, loadSessionModels, createSession,
      selectSession, revertLastTurn, redoLastTurn, askQuestion, setStatus,
      refreshAll, controlToken, renameSession, forkSession, deleteSession,
      compactSession, buildSessionExport, archiveSession, syncArchiveButton, stopRun, apiErrorMessage, loadSessions,
      renderMarkdown, parseImageDataUrl, addPendingImageItem, renderImageChips,
      setSessionMode, getSessionMode, renderPlanBar, loadMessages, handleSseMessage, loadModels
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
    for (let i = 0; i < 32; i++) await Promise.resolve();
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
  globalThis.location.hash = "#/";
  const reloaded = runSpa();
  await flush();
  assert(reloaded.state.sessionModels.ses_1.model === "openai/gpt-4o", "expected sessionModels restored across reload");

  // 8. Tool part renders clean summary header instead of [object Object] / raw JSON blob.
  const toolDetails = reloaded.renderToolPart({
    calls: [{ id: "call_1", name: "read", arguments: JSON.stringify({ path: "src/main.rs" }) }],
  });
  const summaryNode = toolDetails.children[0];
  assert(summaryNode.textContent.includes("read") && summaryNode.textContent.includes("src/main.rs"), "unexpected tool summary: " + summaryNode.textContent);
  assert(!summaryNode.textContent.includes("[object Object]"), "summary must never show [object Object]");

  // 9. Per-session canRedo state across session switches.
  reloaded.state.models = spa.state.models;
  reloaded.state.sessions = [
    { id: "ses_1", title: "One", agent: "build", status: "idle" },
    { id: "ses_2", title: "Two", agent: "build", status: "idle" },
  ];
  await reloaded.selectSession("ses_1");
  await reloaded.revertLastTurn();
  assert(element("redo").disabled === false, "expected redo enabled for ses_1 after revert");
  await reloaded.selectSession("ses_2");
  assert(element("redo").disabled === true, "expected redo disabled on ses_2 without its own revert");
  await reloaded.selectSession("ses_1");
  assert(element("redo").disabled === false, "expected redo re-enabled when returning to ses_1");
  await reloaded.redoLastTurn();
  assert(element("redo").disabled === true, "expected redo disabled after redo on ses_1");

  // 10. /models <arg> routes to handleModelCommand (idle and running) instead of /command.
  const cmdMark = apiCalls.length;
  await reloaded.submitPrompt("/models anthropic/claude-sonnet-4");
  assert(element("model-select").value === "anthropic/claude-sonnet-4", "expected /models arg to switch model");
  assert(!apiCalls.slice(cmdMark).some((c) => c.url.includes("/command")), "/models arg must not hit /command");
  reloaded.setStatus("running");
  element("prompt").value = "/models openai/gpt-4o";
  const runningCmdMark = apiCalls.length;
  await reloaded.submitPrompt("/models openai/gpt-4o");
  assert(element("model-select").value === "anthropic/claude-sonnet-4", "/models while running must not switch model");
  assert(!apiCalls.slice(runningCmdMark).some((c) => c.url.includes("/steer")), "/models while running must not steer");
  reloaded.setStatus("idle");

  // 11. question.asked with options=[] and allow_freeform=false falls back to freeform input.
  let qOptsWrap = element("question-options");
  qOptsWrap.querySelectorAll = () => [];
  reloaded.askQuestion({
    sessionID: "ses_1",
    questionID: "q_deadlock_guard",
    prompt: { question: "Fallback input?", options: [], allow_freeform: false },
  });
  assert(element("question-dialog").open === true, "expected question dialog open");
  assert(element("question-text-wrap").hidden === false, "expected freeform fallback shown when options is empty");
  element("question-text").value = "yes";
  element("question-form").dispatchEvent("submit", { preventDefault() {} });
  await flush();
  const qCall = apiCalls.find((c) => c.url.includes("q_deadlock_guard"));
  assert(qCall && JSON.parse(qCall.body).text === "yes", "expected freeform fallback submit to send answer");

  // 12. Initial EventSource onopen calls resyncSession().
  reloaded.state.hasEvents = true;
  reloaded.connect();
  const openMark = apiCalls.length;
  await source.onopen();
  assert(
    apiCalls.slice(openMark).some((c) => c.url.includes("/session/ses_1/message")),
    "expected initial EventSource onopen to trigger resyncSession"
  );

  // 13. Authenticated /event: probeEvents passes Bearer header and connect() uses fetch streaming SSE reader.
  const origFetch = globalThis.fetch;
  const origSetTimeout = globalThis.setTimeout;
  const origEventSource = globalThis.EventSource;
  storage.set("freedas.token", "tok_secret_123");
  const authedSpa = runSpa();
  await new Promise((r) => origSetTimeout(r, 15));
  authedSpa.closeEventStream();

  let esConstructedWithToken = false;
  globalThis.EventSource = class {
    constructor(url) { esConstructedWithToken = true; this.url = url; }
    close() {}
  };
  let streamCallCount = 0;
  const sseFetchHeaders = [];
  const sseTextChunks = [
    [
      ": keepalive\n\n",
      "id: 101\ndata: {\"type\":\"server.connected\"}\n\n",
      "id: 102\ndata: {\"type\":\"message.part.delta\",\"sessionID\":\"ses_1\",\"text\":\"streamed\"}\n\n",
    ],
    [
      "id: 103\ndata: {\"type\":\"message.part.delta\",\"sessionID\":\"ses_1\",\"text\":\"_resumed\"}\n\n",
    ],
  ];
  let scheduledReconnects = 0;
  globalThis.setTimeout = (fn) => {
    scheduledReconnects += 1;
    if (scheduledReconnects === 1) {
      origSetTimeout(fn, 0);
    }
    return scheduledReconnects;
  };
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    if (u === "/event") {
      sseFetchHeaders.push(options.headers || {});
      if (sseFetchHeaders.length === 1) {
        return {
          ok: true,
          status: 200,
          headers: { get: (k) => (k.toLowerCase() === "content-type" ? "text/event-stream" : null) },
          body: { cancel() {} },
        };
      }
      const chunks = sseTextChunks[streamCallCount] || [];
      streamCallCount += 1;
      let idx = 0;
      const enc = new TextEncoder();
      return {
        ok: true,
        status: 200,
        headers: { get: (k) => (k.toLowerCase() === "content-type" ? "text/event-stream" : null) },
        body: {
          getReader() {
            return {
              async read() {
                if (idx < chunks.length) {
                  return { value: enc.encode(chunks[idx++]), done: false };
                }
                return { value: undefined, done: true };
              },
              cancel() {},
            };
          },
          cancel() {},
        },
      };
    }
    return origFetch(url, options);
  };
  authedSpa.state.current = "ses_1";
  element("live-text").textContent = "";
  await authedSpa.probeEvents();
  assert(authedSpa.state.hasEvents === true, "expected probeEvents to succeed with Bearer token");
  assert(sseFetchHeaders[0].authorization === "Bearer tok_secret_123", "expected Authorization header on probeEvents");
  authedSpa.connect();
  await new Promise((r) => origSetTimeout(r, 30));
  authedSpa.closeEventStream();
  assert(!esConstructedWithToken, "connect() must not use EventSource when controlToken is set");
  assert(sseFetchHeaders[1].authorization === "Bearer tok_secret_123", "expected Authorization header on fetch SSE stream");
  assert(sseFetchHeaders[2] && sseFetchHeaders[2]["last-event-id"] === "102", "expected reconnect with Last-Event-ID, got " + JSON.stringify(sseFetchHeaders));
  assert(element("live-text").textContent.includes("streamed_resumed"), "expected authenticated SSE frames to reach live transcript");
  globalThis.fetch = origFetch;
  globalThis.setTimeout = origSetTimeout;
  globalThis.EventSource = origEventSource;
  storage.delete("freedas.token");
  sessionMap.delete("freedas.token");

  // 14. 401 API/SSE opens auth dialog; connect saves token to sessionStorage, retries refreshAll(), and opens SSE.
  let sseOpenedAfterAuth = false;
  globalThis.setTimeout = () => 1;
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    const auth = (options.headers && options.headers.authorization) || "";
    if (u === "/global/health") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({ healthy: true, version: "0.1.0" }),
      };
    }
    if (auth !== "Bearer tok_session_999") {
      return {
        ok: false, status: 401, statusText: "Unauthorized",
        headers: { get: () => "application/json" },
        text: async () => "{\"error\":\"unauthorized\"}",
        json: async () => ({ error: "unauthorized" }),
      };
    }
    if (u === "/event") {
      sseOpenedAfterAuth = true;
      return {
        ok: true, status: 200,
        headers: { get: (k) => (k.toLowerCase() === "content-type" ? "text/event-stream" : null) },
        body: {
          getReader() { return { async read() { return { value: undefined, done: true }; }, cancel() {} }; },
          cancel() {},
        },
      };
    }
    if (u.startsWith("/session")) {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [],
      };
    }
    return {
      ok: true, status: 200, headers: { get: () => "application/json" },
      json: async () => [],
    };
  };
  element("auth-dialog").open = false;
  const authFlowSpa = runSpa();
  await flush();
  assert(element("auth-dialog").open === true, "expected 401 on init to open auth-dialog");
  assert(element("conn").textContent === "auth required", "expected conn='auth required'");
  element("auth-token-input").value = "tok_session_999";
  await new Promise((r) => origSetTimeout(r, 5));
  element("auth-form").dispatchEvent("submit", { preventDefault() {} });
  await new Promise((r) => origSetTimeout(r, 25));
  authFlowSpa.closeEventStream();
  assert(sessionMap.get("freedas.token") === "tok_session_999", "expected token saved to sessionStorage");
  assert(!storage.has("freedas.token"), "server token should save to sessionStorage, not localStorage");
  assert(element("auth-dialog").open === false, "expected auth-dialog to close after refreshAll succeeds");
  assert(sseOpenedAfterAuth === true, "expected authenticated /event SSE connection after login");
  sessionMap.delete("freedas.token");
  globalThis.fetch = origFetch;
  globalThis.setTimeout = origSetTimeout;

  // 15. Slash-command autocomplete hints in #prompt: default active index 0, Enter completes, no DOM rebuild on ArrowDown/ArrowUp.
  const promptEl = element("prompt");
  const hintsEl = element("slash-hints");
  promptEl.value = "/mo";
  promptEl.dispatchEvent("input", {});
  assert(hintsEl.hidden === false, "expected slash-hints visible when typing /mo");
  assert(hintsEl.children.length >= 2, "expected /model and /models suggestions");
  assert(promptEl.getAttribute("aria-expanded") === "true", "expected aria-expanded=true");
  assert(promptEl.getAttribute("aria-activedescendant") === "slash-hint-0", "expected default top suggestion active");
  const firstNodeRef = hintsEl.children[0];
  promptEl.dispatchEvent("keydown", { key: "ArrowDown", preventDefault() {} });
  assert(hintsEl.children[0] === firstNodeRef, "ArrowDown must not rebuild slash-hint DOM nodes");
  assert(promptEl.getAttribute("aria-activedescendant") === "slash-hint-1", "expected ArrowDown to move activedescendant");
  assert(hintsEl.children[1].getAttribute("aria-selected") === "true", "expected second option selected");
  promptEl.dispatchEvent("keydown", { key: "ArrowUp", preventDefault() {} });
  assert(promptEl.getAttribute("aria-activedescendant") === "slash-hint-0", "expected ArrowUp to return to top");
  promptEl.dispatchEvent("keydown", { key: "n", ctrlKey: true, preventDefault() {} });
  assert(promptEl.getAttribute("aria-activedescendant") === "slash-hint-1", "expected Ctrl+N to move activedescendant");
  promptEl.dispatchEvent("keydown", { key: "p", ctrlKey: true, preventDefault() {} });
  assert(promptEl.getAttribute("aria-activedescendant") === "slash-hint-0", "expected Ctrl+P to return to top");
  promptEl.dispatchEvent("keydown", { key: "Enter", shiftKey: false, isComposing: false, preventDefault() {} });
  assert(promptEl.value === "/model ", "expected Enter to complete '/model ', got " + promptEl.value);
  assert(hintsEl.hidden === true, "expected slash-hints hidden after Enter completion");
  assert(promptEl.getAttribute("aria-expanded") === "false", "expected aria-expanded=false when closed");
  promptEl.value = "plain message";
  promptEl.dispatchEvent("input", {});
  assert(hintsEl.hidden === true, "expected slash-hints hidden for non-slash input");

  // 16. Stale pre-auth 401 race (authGeneration), skip probeEvents when authRequired, and deduplicated 401 banners.
  let resolveDelayed401 = null;
  let probeCalledWhileAuthRequired = false;
  globalThis.fetch = (url, options = {}) => {
    const u = String(url);
    const auth = (options.headers && options.headers.authorization) || "";
    if (u === "/global/health") {
      return Promise.resolve({
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({ healthy: true, version: "0.1.0" }),
      });
    }
    if (auth === "Bearer tok_valid_after_race") {
      if (u === "/event") {
        return Promise.resolve({
          ok: true, status: 200,
          headers: { get: (k) => (k.toLowerCase() === "content-type" ? "text/event-stream" : null) },
          body: { getReader() { return { async read() { return { value: undefined, done: true }; }, cancel() {} }; }, cancel() {} },
        });
      }
      return Promise.resolve({
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [],
      });
    }
    if (u === "/event") {
      probeCalledWhileAuthRequired = true;
    }
    if (u.startsWith("/model") && !resolveDelayed401) {
      return new Promise((resolve) => {
        resolveDelayed401 = () => resolve({
          ok: false, status: 401, statusText: "Unauthorized",
          headers: { get: () => "application/json" },
          text: async () => "{\"error\":\"unauthorized\"}",
        });
      });
    }
    return Promise.resolve({
      ok: false, status: 401, statusText: "Unauthorized",
      headers: { get: () => "application/json" },
      text: async () => "{\"error\":\"unauthorized\"}",
    });
  };
  globalThis.setTimeout = () => 1;
  sessionMap.delete("freedas.token");
  element("auth-dialog").open = false;
  element("banners").replaceChildren();
  const raceSpa = runSpa();
  await flush();
  assert(element("auth-dialog").open === true, "expected 401 to open auth-dialog");
  assert(probeCalledWhileAuthRequired === false, "expected probeEvents skipped while authRequired is true");
  assert(element("banners").children.length === 0, "expected zero duplicate 401 banners behind open auth-dialog");
  element("auth-token-input").value = "tok_valid_after_race";
  element("auth-form").dispatchEvent("submit", { preventDefault() {} });
  await flush();
  assert(element("auth-dialog").open === false, "expected valid login to close auth-dialog");
  assert(raceSpa.state.authRequired === false, "expected authRequired=false after login");
  assert(typeof resolveDelayed401 === "function", "expected delayed pre-auth request");
  resolveDelayed401();
  await flush();
  assert(element("auth-dialog").open === false, "stale pre-auth 401 must NOT reopen auth-dialog");
  assert(raceSpa.state.authRequired === false, "stale pre-auth 401 must NOT reset authRequired=true");
  raceSpa.closeEventStream();
  sessionMap.delete("freedas.token");
  globalThis.fetch = origFetch;
  globalThis.setTimeout = origSetTimeout;

  // 17. @ file autocomplete, Alt+Enter newline, whitespace /cmd args regex, 409 resync, #stop re-enable, #undo disabled while running.
  const wave9Calls = [];
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    const method = options.method || "GET";
    wave9Calls.push({ url: u, method, body: options.body });
    if (u.startsWith("/find/file")) {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [{ path: "crates/freedas-web/src/lib.rs", name: "lib.rs" }],
      };
    }
    if (u === "/session/ses_1/message" && method === "POST") {
      return {
        ok: false, status: 409, statusText: "Conflict",
        headers: { get: () => "application/json" },
        text: async () => "{\"error\":\"session already running\"}",
      };
    }
    if (u === "/session/ses_1/status") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({ sessionID: "ses_1", status: "busy", can_redo: true }),
      };
    }
    if (u === "/session/ses_1/abort") {
      return {
        ok: false, status: 500, statusText: "Internal Server Error",
        headers: { get: () => "application/json" },
        text: async () => "{\"error\":\"abort failed\"}",
      };
    }
    if (u === "/session?limit=40") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [{ id: "ses_1", title: "One", agent: "build", status: "idle", can_redo: true }],
      };
    }
    if (u === "/session/ses_1/message" && method === "GET") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [{ info: { id: "m1", role: "user" }, parts: [{ type: "text", data: { text: "hi" } }] }],
      };
    }
    if (u === "/session/ses_1") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({ id: "ses_1", title: "One", agent: "build", status: "idle", can_redo: true }),
      };
    }
    if (u === "/session/ses_forked" || u === "/session/ses_forked/usage" || u === "/session/ses_forked/message") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => (u.endsWith("/message") ? [] : { id: "ses_forked", title: "Forked" }),
      };
    }
    if (u === "/session/ses_1/fork") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({ id: "ses_forked" }),
      };
    }
    if (u === "/session" && method === "POST") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({ id: "ses_created" }),
      };
    }
    return {
      ok: true, status: 200, headers: { get: () => "application/json" },
      json: async () => ({ ok: true }),
    };
  };
  const w9 = runSpa();
  await flush();
  // can_redo hydrated from /session?limit=40 on load
  assert(w9.state.sessionCanRedo.ses_1 === true, "expected can_redo hydrated on reload");
  await w9.selectSession("ses_1");
  assert(element("redo").disabled === false, "expected redo button enabled on reload from can_redo");

  // @ file autocomplete
  promptEl.value = "check @lib";
  promptEl.selectionStart = promptEl.value.length;
  promptEl.dispatchEvent("input", {});
  await flush();
  assert(hintsEl.hidden === false, "expected file hints visible for @lib");
  promptEl.dispatchEvent("keydown", { key: "Enter", shiftKey: false, isComposing: false, preventDefault() {} });
  assert(promptEl.value === "check @crates/freedas-web/src/lib.rs ", "expected @ completion, got " + promptEl.value);

  // Alt+Enter inserts newline instead of submitting
  const prevSubmitted = element("composer").submitted;
  promptEl.value = "line1";
  promptEl.selectionStart = 5;
  promptEl.selectionEnd = 5;
  promptEl.dispatchEvent("keydown", { key: "Enter", altKey: true, shiftKey: false, isComposing: false, preventDefault() {} });
  assert(element("composer").submitted === prevSubmitted, "Alt+Enter must not submit");
  assert(promptEl.value === "line1\n", "Alt+Enter must insert newline");

  // Slash whitespace regex preserves multiline/tabbed args
  w9.setStatus("idle");
  await w9.submitPrompt("/custom\targ1\narg2");
  const cmdReq = wave9Calls.find((c) => c.url === "/session/ses_1/command" && c.method === "POST");
  assert(cmdReq && JSON.parse(cmdReq.body).name === "custom" && JSON.parse(cmdReq.body).args === "arg1\narg2",
    "expected whitespace regex to parse command and multiline args, got " + JSON.stringify(cmdReq));

  // 409 session already running resyncs instead of leaving error state
  w9.setStatus("idle");
  await w9.submitPrompt("hello while busy");
  assert(w9.state.sessionStatus === "running", "409 must resync status to running, got " + w9.state.sessionStatus);
  assert(element("undo").disabled === true, "expected #undo disabled while running");

  // stopRun re-enables #stop on error and shows clean apiErrorMessage
  await w9.stopRun();
  assert(element("stop").disabled === false, "expected #stop re-enabled when abort errors");
  const lastBannerText = element("banners").children[element("banners").children.length - 1]?.children?.[0]?.textContent || "";
  assert(lastBannerText.includes("abort failed") && !lastBannerText.includes("{\"error\""), "expected apiErrorMessage without raw JSON: " + lastBannerText);

  // 18. #diff-panel focus trap (Tab/Shift+Tab) and Esc restore focus; workspace Esc aborts active run after overlays.
  const b1 = element("diff-scope");
  const b2 = element("close-diff");
  element("diff-panel").querySelectorAll = () => [b1, b2];
  element("diff-panel").hidden = true;
  element("show-diff").hidden = false;
  element("show-diff").focus();
  await w9.loadDiff();
  assert(element("diff-panel").hidden === false, "expected diff-panel open");
  b2.focus();
  let tabPrevented = false;
  element("diff-panel").dispatchEvent("keydown", { key: "Tab", shiftKey: false, preventDefault() { tabPrevented = true; } });
  assert(tabPrevented && activeId === "diff-scope", "Tab at last focusable must wrap to first");
  let shiftTabPrevented = false;
  element("diff-panel").dispatchEvent("keydown", { key: "Tab", shiftKey: true, preventDefault() { shiftTabPrevented = true; } });
  assert(shiftTabPrevented && activeId === "close-diff", "Shift+Tab at first focusable must wrap to last");
  element("workspace").hidden = false;
  w9.setStatus("running");
  const abortCountBeforeEsc = wave9Calls.filter((c) => c.url.includes("/abort")).length;
  globalThis.document.dispatchEvent("keydown", { key: "Escape", preventDefault() {} });
  assert(element("diff-panel").hidden === true, "first Esc must close diff-panel");
  assert(activeId === "show-diff", "Esc closing diff-panel must restore opener focus, got " + activeId);
  assert(wave9Calls.filter((c) => c.url.includes("/abort")).length === abortCountBeforeEsc, "first Esc must only close overlay");
  globalThis.document.dispatchEvent("keydown", { key: "Escape", preventDefault() {} });
  assert(wave9Calls.filter((c) => c.url.includes("/abort")).length === abortCountBeforeEsc + 1, "second Esc on workspace must abort active run");

  // 19. Session actions: Rename, Fork, Compact [focus], Export MD/JSON, Delete, and single route() in createSession.
  w9.setStatus("idle");
  await w9.renameSession("ses_1", "Renamed Title");
  assert(wave9Calls.some((c) => c.url === "/session/ses_1" && c.method === "PATCH" && JSON.parse(c.body).title === "Renamed Title"), "expected PATCH rename");
  await w9.compactSession("ses_1", "auth token");
  assert(wave9Calls.some((c) => c.url === "/session/ses_1/summarize" && JSON.parse(c.body).focus === "auth token"), "expected /summarize with focus");
  const mdOut = w9.buildSessionExport({ id: "ses_1", title: "Renamed Title", agent: "build" }, [{ info: { role: "user" }, parts: [{ type: "text", data: { text: "hi" } }] }], { inputTokens: 10, outputTokens: 20, costUsd: 0.01 }, "markdown");
  assert(mdOut.filename === "ses_1.md" && mdOut.content.includes("# Renamed Title") && mdOut.content.includes("## user"), "expected markdown export");
  const jsonOut = w9.buildSessionExport({ id: "ses_1", title: "Renamed Title" }, [], null, "json");
  assert(jsonOut.filename === "ses_1.json" && JSON.parse(jsonOut.content).session.id === "ses_1", "expected json export");
  await w9.forkSession("ses_1");
  assert(wave9Calls.some((c) => c.url === "/session/ses_1/fork" && c.method === "POST") && w9.state.current === "ses_forked", "expected fork navigation");
  const routeMark = wave9Calls.length;
  await w9.createSession("build");
  // Simulate browser firing hashchange right after location.hash assignment in createSession: must not trigger duplicate route()!
  globalThis.window.dispatchEvent("hashchange", {});
  await flush();
  const createdMsgGets = wave9Calls.slice(routeMark).filter((c) => c.url === "/session/ses_created/message" && c.method === "GET");
  assert(createdMsgGets.length === 1, "expected exactly 1 loadMessages call from createSession, got " + createdMsgGets.length);
  await w9.deleteSession("ses_1");
  assert(wave9Calls.some((c) => c.url === "/session/ses_1" && c.method === "DELETE"), "expected DELETE /session/ses_1");

  // 20. Pre-auth init with health.auth_required=true opens #auth-dialog with zero 401 fetches.
  const preAuthUrls = [];
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    preAuthUrls.push(u);
    if (u === "/global/health") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({ healthy: true, version: "0.1.0", auth_required: true }),
      };
    }
    return {
      ok: false, status: 401, statusText: "Unauthorized",
      headers: { get: () => "application/json" },
      text: async () => "{\"error\":\"unauthorized\"}",
    };
  };
  sessionMap.delete("freedas.token");
  storage.delete("freedas.token");
  element("auth-dialog").open = false;
  runSpa();
  await flush();
  assert(element("auth-dialog").open === true, "expected health.auth_required=true to open auth-dialog directly");
  assert(preAuthUrls.length === 1 && preAuthUrls[0] === "/global/health",
    "expected zero pre-auth API calls before token entry, got " + JSON.stringify(preAuthUrls));

  // 21. Safe DOM Markdown rendering, code block Copy, reply Copy, and #copy-diff.
  globalThis.fetch = origFetch;
  let copiedText = "";
  const origNavDesc = Object.getOwnPropertyDescriptor(globalThis, "navigator");
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: {
      clipboard: {
        async writeText(txt) { copiedText = txt; },
      },
    },
  });
  const mdSpa = runSpa();
  await flush();
  function collectTags(node, tagName, out = []) {
    if (!node) return out;
    if (String(node.id || "").startsWith(tagName + "_")) out.push(node);
    for (const c of node.children || []) {
      if (typeof c === "object") collectTags(c, tagName, out);
    }
    return out;
  }
  function collectAllText(node) {
    if (!node) return "";
    if (typeof node === "string") return node;
    let t = node.textContent || "";
    for (const c of node.children || []) t += collectAllText(c);
    return t;
  }
  const mdSample = [
    "## Summary",
    "",
    "Use **bold**, _italic_, and `inline_code` with [safe](https://example.com) and [xss](javascript:alert(1)).",
    "",
    "> Quote line",
    "",
    "- item one",
    "- item two",
    "",
    "```rust",
    "fn main() {}",
    "```",
    "",
    "| ColA | ColB |",
    "| --- | --- |",
    "| a | b |",
  ].join("\n");
  const mdDom = mdSpa.renderMarkdown(mdSample);
  assert(collectTags(mdDom, "h2").length === 1, "expected h2 heading");
  assert(collectTags(mdDom, "strong").length === 1, "expected strong");
  assert(collectTags(mdDom, "em").length === 1, "expected em");
  assert(collectTags(mdDom, "blockquote").length === 1, "expected blockquote");
  assert(collectTags(mdDom, "ul").length === 1 && collectTags(mdDom, "li").length === 2, "expected ul/li");
  const links = collectTags(mdDom, "a");
  assert(links.length === 1 && links[0].getAttribute("href") === "https://example.com", "only safe https link allowed");
  assert(String(links[0].getAttribute("rel") || "").includes("noopener"), "expected rel=noopener");
  assert(collectAllText(mdDom).includes("xss"), "unsafe link label still rendered safely as text");
  assert(collectTags(mdDom, "table").length === 1, "expected GFM table");
  const tableWrap = mdDom.children.find((c) => c.className === "table-wrap");
  assert(Boolean(tableWrap), "expected .table-wrap around GFM table");
  const codeBlock = mdDom.children.find((c) => c.className === "md-code");
  assert(Boolean(codeBlock), "expected .md-code block");
  const codeCopyBtn = collectTags(codeBlock, "button")[0];
  codeCopyBtn.dispatchEvent("click", {});
  await flush();
  assert(copiedText === "fn main() {}", "expected code block copy button to copy code, got " + copiedText);
  assert(codeCopyBtn.textContent === "Copied", "expected Copied feedback on code button");

  // Assistant reply Copy + #copy-diff
  const copyApiCalls = [];
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    const method = options.method || "GET";
    copyApiCalls.push({ url: u, method, body: options.body });
    if (u === "/session/ses_1/message" && method === "GET") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [{ info: { id: "m1", role: "assistant" }, parts: [{ type: "text", data: { text: "Hello **world**" } }] }],
      };
    }
    if (u === "/session" && method === "POST") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({ id: "ses_created" }),
      };
    }
    if (u.startsWith("/session?limit=")) {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [{ id: "ses_created", title: "New session", agent: "build", status: "idle" }],
      };
    }
    if (u === "/session/ses_created" || u === "/session/ses_created/usage" || u === "/session/ses_created/message") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => (u.endsWith("/message") ? [] : { id: "ses_created", title: "New session", agent: "build", status: "idle" }),
      };
    }
    if (u.startsWith("/session/ses_1/diff")) {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({ files: [{ path: "a.rs", added: 1, removed: 0 }], untracked: [], diff: "+hello\n", source: "working_tree" }),
      };
    }
    return origFetch(url, options);
  };
  mdSpa.state.current = "ses_1";
  await mdSpa.loadMessages("ses_1");
  const replyCopyBtn = collectTags(element("transcript"), "button").find((b) => b.className === "copy-btn");
  assert(Boolean(replyCopyBtn), "expected Copy button on assistant reply");
  replyCopyBtn.dispatchEvent("click", {});
  await flush();
  assert(copiedText === "Hello **world**", "expected assistant reply copy");
  await mdSpa.loadDiff();
  assert(element("copy-diff").disabled === false, "expected #copy-diff enabled when diff non-empty");
  element("copy-diff").dispatchEvent("click", {});
  await flush();
  assert(copiedText === "+hello\n", "expected #copy-diff to copy diff text");

  // 22. Image attachment chips [x] removal + submit payload.
  const imgItem1 = mdSpa.parseImageDataUrl("data:image/png;base64,iVBORw0KGgo=", "shot1.png");
  const imgItem2 = mdSpa.parseImageDataUrl("data:image/jpeg;base64,/9j/4AAQ", "shot2.jpg");
  assert(imgItem1 && imgItem1.media_type === "image/png", "expected png parse");
  assert(mdSpa.addPendingImageItem(imgItem1) && mdSpa.addPendingImageItem(imgItem2), "expected image items added");
  assert(element("image-chips").hidden === false && element("image-chips").children.length === 2, "expected 2 chips");
  const firstRemove = collectTags(element("image-chips").children[0], "button")[0];
  firstRemove.dispatchEvent("click", {});
  assert(mdSpa.state.pendingImages.length === 1 && mdSpa.state.pendingImages[0].name === "shot2.jpg", "expected chip [x] removal");
  const sendMark = copyApiCalls.length;
  await mdSpa.submitPrompt("see image");
  const imgPost = copyApiCalls.slice(sendMark).find((c) => c.url === "/session/ses_1/message" && c.method === "POST");
  assert(imgPost, "expected POST /message with attached image");
  const imgBody = JSON.parse(imgPost.body);
  assert(imgBody.images && imgBody.images.length === 1 && imgBody.images[0].media_type === "image/jpeg", "expected image payload");
  assert(mdSpa.state.pendingImages.length === 0 && element("image-chips").hidden === true, "expected chips cleared after send");

  // 23. Plan mode toggle (Default / Plan) + "Implement this plan?" bar.
  mdSpa.state.sessions = [{ id: "ses_1", title: "One", agent: "build", status: "idle" }];
  mdSpa.setStatus("running");
  element("mode-plan").dispatchEvent("click", {});
  assert(mdSpa.getSessionMode("ses_1") === "default", "mode toggle must be blocked while running");
  mdSpa.setStatus("idle");
  element("mode-plan").dispatchEvent("click", {});
  assert(mdSpa.getSessionMode("ses_1") === "plan", "expected Plan mode active");
  const planMark = copyApiCalls.length;
  await mdSpa.submitPrompt("plan this");
  const planPost = copyApiCalls.slice(planMark).find((c) => c.url === "/session/ses_1/message" && c.method === "POST");
  const planBody = JSON.parse(planPost.body);
  assert(planBody.agent === "plan" && planBody.collab_mode === "plan", "expected plan agent and collab_mode");
  await mdSpa.handleSseMessage(JSON.stringify({
    type: "message.part.updated",
    sessionID: "ses_1",
    text: "## Plan\n1. Step one",
    completed: true,
    plan_mode: true,
    agent: "plan",
  }));
  assert(element("plan-bar").hidden === false, "expected Implement this plan? bar visible");
  assert(element("plan-bar-summary").textContent.includes("Plan"), "expected plan summary");
  element("plan-stay").dispatchEvent("click", {});
  assert(element("plan-bar").hidden === true && mdSpa.getSessionMode("ses_1") === "plan", "Stay in Plan keeps plan mode");
  await mdSpa.handleSseMessage(JSON.stringify({
    type: "message.part.updated",
    sessionID: "ses_1",
    text: "## Plan\n1. Step two",
    completed: true,
    plan_mode: true,
  }));
  const implMark = copyApiCalls.length;
  element("plan-implement").dispatchEvent("click", {});
  await flush();
  const implPost = copyApiCalls.slice(implMark).find((c) => c.url === "/session/ses_1/message" && c.method === "POST");
  assert(implPost && JSON.parse(implPost.body).collab_mode === "default" && JSON.parse(implPost.body).agent === "build",
    "Implement must switch back to default/build mode");

  // Clear & implement creates a fresh session and submits plan text.
  mdSpa.setStatus("idle");
  mdSpa.state.current = "ses_1";
  mdSpa.setSessionMode("ses_1", "plan");
  await mdSpa.handleSseMessage(JSON.stringify({
    type: "message.part.updated",
    sessionID: "ses_1",
    text: "## Plan\n1. Fresh step",
    completed: true,
    plan_mode: true,
  }));
  const clearMark = copyApiCalls.length;
  element("plan-clear-implement").dispatchEvent("click", {});
  await flush();
  const createdPost = copyApiCalls.slice(clearMark).find((c) => c.url === "/session" && c.method === "POST");
  const clearMsgPost = copyApiCalls.slice(clearMark).find((c) => c.url === "/session/ses_created/message" && c.method === "POST");
  assert(createdPost && clearMsgPost, "Clear & implement must create new session and send plan");
  assert(JSON.parse(clearMsgPost.body).text.includes("Fresh step") && JSON.parse(clearMsgPost.body).collab_mode === "default",
    "Clear & implement must send plan text in default mode");

  // message.part.updated followed by session.idle must reload messages once (on session.idle)
  // and background-session message.part.updated + session.idle must reload sessions once.
  mdSpa.state.current = "ses_1";
  const dedupMark = copyApiCalls.length;
  await mdSpa.handleSseMessage(JSON.stringify({
    type: "message.part.updated",
    sessionID: "ses_1",
    text: "Final reply",
    completed: true,
  }));
  await mdSpa.handleSseMessage(JSON.stringify({
    type: "session.idle",
    sessionID: "ses_1",
  }));
  const msgGetsAfterActiveTurn = copyApiCalls
    .slice(dedupMark)
    .filter((c) => c.url === "/session/ses_1/message" && (c.method || "GET") === "GET");
  assert(
    msgGetsAfterActiveTurn.length === 1,
    `expected 1 loadMessages call across message.part.updated + session.idle, got ${msgGetsAfterActiveTurn.length}`
  );
  const bgMark = copyApiCalls.length;
  await mdSpa.handleSseMessage(JSON.stringify({
    type: "message.part.updated",
    sessionID: "ses_bg",
    text: "Background reply",
    completed: true,
  }));
  await mdSpa.handleSseMessage(JSON.stringify({
    type: "session.idle",
    sessionID: "ses_bg",
  }));
  const bgSessionGets = copyApiCalls
    .slice(bgMark)
    .filter((c) => c.url.startsWith("/session?") && (c.method || "GET") === "GET");
  assert(
    bgSessionGets.length === 1,
    `expected 1 loadSessions call across background message.part.updated + session.idle, got ${bgSessionGets.length}`
  );

  // 24. messagesSeq guard: overlapping submitPrompt + message.updated fetches never regress transcript state.
  let resolveStaleGet = null;
  let rejectStaleGet = null;
  let messageGetIndex = 0;
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    const method = options.method || "GET";
    if (u === "/session/ses_1/message" && method === "GET") {
      messageGetIndex += 1;
      if (messageGetIndex === 1) {
        return new Promise((resolve) => {
          resolveStaleGet = () => resolve({
            ok: true, status: 200, headers: { get: () => "application/json" },
            json: async () => [{ info: { id: "m1", role: "user" }, parts: [{ type: "text", data: { text: "stale-only-user" } }] }],
          });
        });
      }
      if (messageGetIndex === 2) {
        return {
          ok: true, status: 200, headers: { get: () => "application/json" },
          json: async () => [
            { info: { id: "m1", role: "user" }, parts: [{ type: "text", data: { text: "user-prompt" } }] },
            { info: { id: "m2", role: "assistant" }, parts: [{ type: "text", data: { text: "latest-assistant-reply" } }] },
          ],
        };
      }
      if (messageGetIndex === 3) {
        return new Promise((_, reject) => {
          rejectStaleGet = () => reject(new Error("stale network drop"));
        });
      }
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [
          { info: { id: "m1", role: "user" }, parts: [{ type: "text", data: { text: "user-prompt" } }] },
          { info: { id: "m2", role: "assistant" }, parts: [{ type: "text", data: { text: "fresh-after-error" } }] },
        ],
      };
    }
    return origFetch(url, options);
  };
  mdSpa.state.current = "ses_1";
  const stalePromise = mdSpa.loadMessages("ses_1");
  await mdSpa.handleSseMessage(JSON.stringify({ type: "message.updated", sessionID: "ses_1" }));
  assert(collectAllText(element("transcript")).includes("latest-assistant-reply"), "expected newer loadMessages to render assistant reply");
  assert(typeof resolveStaleGet === "function", "expected first loadMessages fetch still pending");
  resolveStaleGet();
  await stalePromise;
  const textAfterStale = collectAllText(element("transcript"));
  assert(textAfterStale.includes("latest-assistant-reply"), "stale loadMessages response must not overwrite newer transcript");
  assert(!textAfterStale.includes("stale-only-user"), "stale response text must not replace newer transcript");

  element("banners").replaceChildren();
  const staleErrPromise = mdSpa.loadMessages("ses_1");
  await mdSpa.loadMessages("ses_1");
  assert(collectAllText(element("transcript")).includes("fresh-after-error"), "expected fresh transcript rendered");
  rejectStaleGet();
  await staleErrPromise;
  assert(collectAllText(element("transcript")).includes("fresh-after-error"), "stale rejection must not wipe newer transcript");
  assert(element("banners").children.length === 0, "stale loadMessages failure must not raise an error banner");

  // 25. #/models and #refresh-models call /model?refresh=true so newly discovered models appear live.
  let refreshPhase = 1;
  const modelUrls = [];
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    if (u.startsWith("/model")) {
      modelUrls.push(u);
      const list = refreshPhase === 1
        ? [{ id: "m1", full_id: "custom/m1", configured: true, variants: [], tier: "mid", context: 128000 }]
        : [
            { id: "m1", full_id: "custom/m1", configured: true, variants: [], tier: "mid", context: 128000 },
            { id: "live-2", full_id: "custom/live-2", configured: true, variants: ["high"], tier: "mid", context: 250000 },
          ];
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => list };
    }
    if (u === "/provider") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => [{ id: "custom", connected: true, detail: "custom", login_methods: [] }] };
    }
    if (u === "/config") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ model: "custom/m1" }) };
    }
    return origFetch(url, options);
  };
  globalThis.location.hash = "#/models";
  await mdSpa.route();
  assert(modelUrls.includes("/model?refresh=true"), "expected #/models to fetch /model?refresh=true, got " + JSON.stringify(modelUrls));
  assert(mdSpa.state.models.some((m) => m.full_id === "custom/m1"), "expected initial discovered model");
  const refreshBtn = collectTags(element("page"), "button").find((b) => b.getAttribute("id") === "refresh-models");
  assert(Boolean(refreshBtn), "expected #refresh-models button on #/models");
  refreshPhase = 2;
  const markRefresh = modelUrls.length;
  refreshBtn.dispatchEvent("click", {});
  await flush();
  assert(modelUrls.slice(markRefresh).includes("/model?refresh=true"), "expected Refresh models button to call /model?refresh=true");
  assert(mdSpa.state.models.some((m) => m.full_id === "custom/live-2"), "expected live-discovered model in state.models");
  assert(collectAllText(element("page")).includes("custom/live-2"), "expected live-discovered model rendered in #/models table");
  assert(
    collectTags(element("model-select"), "option").some((o) => o.value === "custom/live-2"),
    "expected live-discovered model synced into #model-select"
  );

  // 26. #/settings and #/mcp notes accurately explain JSONC comment preservation.
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    if (u === "/config") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ model: "openai/gpt-4o", sandbox: { mode: "auto", network: "deny" } }) };
    }
    if (u === "/mcp") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => [] };
    }
    return origFetch(url, options);
  };
  globalThis.location.hash = "#/settings";
  await mdSpa.route();
  const settingsText = collectAllText(element("page"));
  assert(settingsText.includes("preserves existing JSONC comments"), "expected #/settings to note JSONC comment preservation");
  assert(!settingsText.includes("comments in the original JSONC file are lost"), "stale JSONC loss note must not appear in #/settings");

  globalThis.location.hash = "#/mcp";
  await mdSpa.route();
  const mcpText = collectAllText(element("page"));
  assert(mcpText.includes("preserving existing JSONC comments"), "expected #/mcp to note JSONC comment preservation");
  assert(!mcpText.includes("comments in the original JSONC file are lost"), "stale JSONC loss warning must not appear in #/mcp");

  // 27. #/settings Save updates `cfg = res` so re-saving or reverting a key works properly.
  let serverCfg = { model: "openai/gpt-4o", theme: "dark", sandbox: { mode: "auto", network: "deny" } };
  const patchCalls = [];
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    if (u === "/config" && (!options.method || options.method === "GET")) {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ ...serverCfg }) };
    }
    if (u === "/config" && options.method === "PATCH") {
      const body = JSON.parse(options.body || "{}");
      patchCalls.push(body);
      serverCfg = { ...serverCfg, ...body };
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ ...serverCfg }) };
    }
    return origFetch(url, options);
  };
  globalThis.location.hash = "#/settings";
  await mdSpa.route();
  const cfgEditor = collectTags(element("page"), "textarea").find((t) => t.getAttribute("id") === "config-json");
  assert(Boolean(cfgEditor), "expected #config-json textarea on #/settings");
  const saveBtn = collectTags(element("page"), "button").find((b) => b.textContent === "Save");
  assert(Boolean(saveBtn), "expected Save button on #/settings");

  // First edit: change model from openai/gpt-4o to anthropic/claude-sonnet-4-5.
  cfgEditor.value = JSON.stringify({ ...serverCfg, model: "anthropic/claude-sonnet-4-5" }, null, 2);
  saveBtn.dispatchEvent("click", {});
  await flush();
  assert(patchCalls.length === 1, "expected first PATCH /config call");
  assert(patchCalls[0].model === "anthropic/claude-sonnet-4-5", "expected patched model");

  // Clicking Save again with no further edits must report No changes without issuing PATCH.
  saveBtn.dispatchEvent("click", {});
  await flush();
  assert(patchCalls.length === 1, "unchanged post-save editor must not send another PATCH");
  const settingsStatus = collectTags(element("page"), "p").map((p) => p.textContent).join("\n");
  assert(settingsStatus.includes("No changes to save."), "expected No changes to save after no-op Save, got: " + settingsStatus);

  // Reverting model back to openai/gpt-4o must detect the change against updated `cfg` and PATCH.
  cfgEditor.value = JSON.stringify({ ...serverCfg, model: "openai/gpt-4o" }, null, 2);
  saveBtn.dispatchEvent("click", {});
  await flush();
  assert(patchCalls.length === 2, "expected revert edit to issue PATCH /config instead of No changes");
  assert(patchCalls[1].model === "openai/gpt-4o", "expected reverted model in second PATCH");

  // 28. #/usage uses a single batched GET /session/usage request instead of N+1 per-session fetches.
  const usageUrls = [];
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    usageUrls.push(u);
    if (u === "/session/status") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ ses_u1: "idle", ses_u2: "busy" }) };
    }
    if (u === "/session?limit=40") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [
          { id: "ses_u1", title: "Alpha", agent: "build", status: "idle" },
          { id: "ses_u2", title: "Beta", agent: "build", status: "busy" },
        ],
      };
    }
    if (u === "/session/usage?limit=40") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({
          ses_u1: { sessionID: "ses_u1", inputTokens: 1000, outputTokens: 250, costUsd: 0.125 },
          ses_u2: { sessionID: "ses_u2", inputTokens: 500, outputTokens: 100, costUsd: 0.05 },
        }),
      };
    }
    return origFetch(url, options);
  };
  globalThis.location.hash = "#/usage";
  await mdSpa.route();
  assert(
    usageUrls.filter((u) => u === "/session/usage?limit=40").length === 1,
    "expected exactly 1 batched /session/usage?limit=40 request, got: " + JSON.stringify(usageUrls)
  );
  assert(
    !usageUrls.some((u) => /^\/session\/ses_u\d+\/usage$/.test(u)),
    "must not fire N+1 per-session usage requests: " + JSON.stringify(usageUrls)
  );
  const usageText = collectAllText(element("page"));
  assert(usageText.includes("$0.1750"), "expected summed cost $0.1750 on #/usage, got: " + usageText);
  assert(usageText.includes("Alpha") && usageText.includes("Beta"), "expected session rows on #/usage");

  // 29. renderToolResultPart renders data.diff (and data.metadata.diff) plus ok/error status badges.
  const okResult = reloaded.renderToolResultPart({
    tool: "edit",
    ok: true,
    output: "updated file",
    diff: "--- a/a.rs\n+++ b/a.rs\n@@ -1 +1 @@\n-old\n+new",
  });
  const okText = collectAllText(okResult);
  assert(okText.includes("ok") && okText.includes("diff") && okText.includes("+new"), "expected ok badge and formatted diff: " + okText);
  assert(Boolean(okResult.querySelector(".diff-pre")), "expected .diff-pre element for formatted diff");
  assert(Boolean(okResult.querySelector(".add")) && Boolean(okResult.querySelector(".del")), "expected .add and .del spans in diff preview");

  const errResult = reloaded.renderToolResultPart({
    tool: "bash",
    ok: false,
    output: "command failed",
    metadata: { diff: "+fallback-meta-diff" },
  });
  const errText = collectAllText(errResult);
  assert(errText.includes("error") && errText.includes("+fallback-meta-diff"), "expected error badge and metadata.diff: " + errText);
  assert(String(errResult.className).includes("tool-result-err"), "expected tool-result-err class on failed tool result");

  // 30-33. Functional #/skills, #/mcp delete, #/plugins, and #/memory pages.
  let mcpServers = [
    { name: "docs", scope: "project", state: "connected", tools: 2, prompts: 1, error: null },
    { name: "user_mcp", scope: "global", state: "connected", tools: 1, prompts: 0, error: null },
  ];
  let memoryRows = [{ id: "mem_1", kind: "fact", text: "Repo uses cargo locked tests" }];
  const pageApiCalls = [];
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    const method = options.method || "GET";
    pageApiCalls.push({ u, method, body: options.body });
    if (u === "/skill") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [{ id: "ship", name: "ship", description: "Ship release", scope: "project", autoinvoke: true, autogenerated: false, shadowed: false }],
      };
    }
    if (u === "/command") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [{ name: "lint", description: "Run lint", mcp: false }],
      };
    }
    if (u === "/mcp" && method === "GET") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => mcpServers };
    }
    if (u === "/mcp/docs" && method === "DELETE") {
      mcpServers = mcpServers.filter((s) => s.name !== "docs");
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ ok: true, removed: true }) };
    }
    if (u === "/mcp/user_mcp?scope=global" && method === "DELETE") {
      mcpServers = mcpServers.filter((s) => s.name !== "user_mcp");
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ ok: true, removed: true, scope: "global" }) };
    }
    if (u === "/plugin") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [{ id: "audit", kind: "wasm", scope: "project", configured: false }],
      };
    }
    if (u.startsWith("/memory/mem_1") && method === "DELETE") {
      memoryRows = memoryRows.filter((m) => m.id !== "mem_1");
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ ok: true, deleted: true }) };
    }
    if (u.startsWith("/memory") && method === "POST") {
      const payload = JSON.parse(options.body || "{}");
      memoryRows.push({ id: "mem_2", kind: payload.kind, text: payload.text });
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ ok: true, id: "mem_2" }) };
    }
    if (u.startsWith("/memory") && method === "GET") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => memoryRows };
    }
    return origFetch(url, options);
  };

  globalThis.location.hash = "#/skills";
  await reloaded.route();
  const skillsText = collectAllText(element("page"));
  assert(skillsText.includes("/ship") && skillsText.includes("Ship release"), "expected #/skills to render discovered skill: " + skillsText);
  assert(!skillsText.includes("no /skills endpoint"), "stale /skills placeholder must be gone");

  globalThis.location.hash = "#/mcp";
  await reloaded.route();
  const mcpScopeText = collectAllText(element("page"));
  assert(mcpScopeText.includes("docs") && mcpScopeText.includes("project"), "expected project MCP scope badge: " + mcpScopeText);
  assert(mcpScopeText.includes("user_mcp") && mcpScopeText.includes("global"), "expected global MCP scope badge: " + mcpScopeText);
  const removeMcpBtn = collectTags(element("page"), "button").find((b) => b.textContent === "Remove");
  const removeGlobalMcpBtn = collectTags(element("page"), "button").find((b) => b.textContent === "Remove global");
  assert(Boolean(removeMcpBtn) && Boolean(removeGlobalMcpBtn), "expected Remove and Remove global MCP buttons");
  removeMcpBtn.dispatchEvent("click", {});
  await flush();
  assert(pageApiCalls.some((c) => c.u === "/mcp/docs" && c.method === "DELETE"), "expected DELETE /mcp/docs");
  const removeGlobalAfterReload = collectTags(element("page"), "button").find((b) => b.textContent === "Remove global");
  assert(Boolean(removeGlobalAfterReload), "expected Remove global button to remain after project delete");
  removeGlobalAfterReload.dispatchEvent("click", {});
  await flush();
  assert(pageApiCalls.some((c) => c.u === "/mcp/user_mcp?scope=global" && c.method === "DELETE"), "expected DELETE /mcp/user_mcp?scope=global");

  globalThis.location.hash = "#/plugins";
  await reloaded.route();
  const pluginsText = collectAllText(element("page"));
  assert(pluginsText.includes("audit") && pluginsText.includes("wasm"), "expected #/plugins to render plugin list: " + pluginsText);
  assert(!pluginsText.includes("no plugins API"), "stale /plugins stub must be gone");

  globalThis.location.hash = "#/memory";
  await reloaded.route();
  const memTextBefore = collectAllText(element("page"));
  assert(memTextBefore.includes("Repo uses cargo locked tests"), "expected #/memory list: " + memTextBefore);
  assert(!memTextBefore.includes("no memory API"), "stale /memory stub must be gone");
  const forgetBtn = collectTags(element("page"), "button").find((b) => b.textContent === "Forget");
  assert(Boolean(forgetBtn), "expected Forget button on #/memory");
  forgetBtn.dispatchEvent("click", {});
  await flush();
  assert(pageApiCalls.some((c) => c.u === "/memory/mem_1" && c.method === "DELETE"), "expected DELETE /memory/mem_1");

  // 34. Compaction timeline collapses pre-boundary messages and anchors summary at keepFromMessageID.
  reloaded.state.current = "ses_compact";
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    if (u === "/session/ses_compact/message") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [
          { info: { id: "m_old_u", role: "user" }, parts: [{ type: "text", data: { text: "old compacted prompt" } }] },
          { info: { id: "m_old_a", role: "assistant" }, parts: [{ type: "text", data: { text: "old compacted answer" } }] },
          { info: { id: "m_keep_u", role: "user" }, parts: [{ type: "text", data: { text: "kept prompt" } }] },
          { info: { id: "m_keep_a", role: "assistant" }, parts: [{ type: "text", data: { text: "kept answer" } }] },
          { info: { id: "m_comp", role: "system", compaction: true, keepFromMessageID: "m_keep_u" }, parts: [{ type: "compaction", data: { summary: "Earlier steps summarized." } }] },
          { info: { id: "m_post_u", role: "user" }, parts: [{ type: "text", data: { text: "post prompt" } }] },
        ],
      };
    }
    return origFetch(url, options);
  };
  await reloaded.loadMessages("ses_compact");
  const children = element("transcript").children;
  assert(children.length === 5, "expected [compaction-history, compaction-turn, m_keep_u, m_keep_a, m_post_u], got " + children.length);
  assert(String(children[0].className).includes("compaction-history"), "expected compacted history first");
  assert(collectAllText(children[0]).includes("Older turns compacted (2 messages)"), "expected 2 collapsed pre-boundary turns");
  assert(collectAllText(children[0]).includes("old compacted answer"), "expected pre-boundary turns inside collapsible history");
  assert(String(children[1].className).includes("compaction-turn"), "expected compaction anchor right before kept tail");
  assert(collectAllText(children[1]).includes("Context compacted: Earlier steps summarized."), "expected anchored compaction summary text");
  assert(collectAllText(children[2]).includes("kept prompt"), "expected keepFromMessageID turn immediately after compaction anchor");
  assert(collectAllText(children[4]).includes("post prompt"), "expected post-compaction turn last");

  // 35. Repeated compactions keep every earlier summary in the collapsed history.
  reloaded.state.current = "ses_compact2";
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    if (u === "/session/ses_compact2/message") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [
          { info: { id: "n_old_u", role: "user" }, parts: [{ type: "text", data: { text: "very old prompt" } }] },
          { info: { id: "n_comp1", role: "system", compaction: true }, parts: [{ type: "compaction", data: { summary: "First summary kept." } }] },
          { info: { id: "n_mid_u", role: "user" }, parts: [{ type: "text", data: { text: "middle prompt" } }] },
          { info: { id: "n_keep_u", role: "user" }, parts: [{ type: "text", data: { text: "second kept prompt" } }] },
          { info: { id: "n_comp2", role: "system", compaction: true, keepFromMessageID: "n_keep_u" }, parts: [{ type: "compaction", data: { summary: "Second summary." } }] },
        ],
      };
    }
    return origFetch(url, options);
  };
  await reloaded.loadMessages("ses_compact2");
  const multi = element("transcript").children;
  const multiHistory = collectAllText(multi[0]);
  assert(String(multi[0].className).includes("compaction-history"), "expected compacted history first");
  assert(multiHistory.includes("First summary kept."), "earlier compaction summary must stay in history: " + multiHistory);
  assert(multiHistory.includes("very old prompt") && multiHistory.includes("middle prompt"), "expected old turns in history: " + multiHistory);
  assert(collectAllText(multi[1]).includes("Second summary."), "expected latest compaction anchor");

  // 36. #/mcp Add form exposes a project/global scope selector.
  globalThis.location.hash = "#/mcp";
  await reloaded.route();
  const scopeSelect = element("page").querySelector("#mcp-scope");
  assert(Boolean(scopeSelect), "expected #mcp-scope selector on the MCP add form");
  assert(collectAllText(scopeSelect).includes("global") && collectAllText(scopeSelect).includes("project"), "expected project and global scope options");

  // 37. Shared local slash dispatcher supports /title, /clear, and idle /stop without spurious /command or /steer.
  promptEl.value = "/tit";
  promptEl.dispatchEvent("input", {});
  assert(hintsEl.hidden === false && collectAllText(hintsEl).includes("/title"), "expected /title autocomplete hint");
  promptEl.value = "/cl";
  promptEl.dispatchEvent("input", {});
  assert(hintsEl.hidden === false && collectAllText(hintsEl).includes("/clear"), "expected /clear autocomplete hint");
  promptEl.value = "";
  promptEl.dispatchEvent("input", {});

  const slashCalls = [];
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    const method = options.method || "GET";
    slashCalls.push({ u, method, body: options.body });
    if (u === "/session") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => [{ id: "ses_1", title: "Updated Title", agent: "build", status: "idle" }] };
    }
    return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({}) };
  };
  reloaded.state.current = "ses_1";
  reloaded.state.sessions = [{ id: "ses_1", title: "One", agent: "build", status: "idle" }];
  reloaded.setStatus("idle");
  await reloaded.submitPrompt("/title Updated Title");
  assert(slashCalls.some((c) => c.u === "/session/ses_1" && c.method === "PATCH" && JSON.parse(c.body).title === "Updated Title"), "expected /title to PATCH session title");
  element("new-dialog").close();
  await reloaded.submitPrompt("/clear");
  assert(element("new-dialog").open === true, "expected /clear to open #new-dialog");
  element("new-dialog").close();
  await reloaded.submitPrompt("/stop");
  assert(collectAllText(element("banners")).includes("No active run to stop."), "expected idle /stop note banner");
  assert(!slashCalls.some((c) => c.u.includes("/command")), "local /title, /clear, and idle /stop must not hit /command");
  reloaded.setStatus("running");
  await reloaded.submitPrompt("/clear");
  assert(!slashCalls.some((c) => c.u.includes("/steer")), "running /clear must not steer");
  assert(collectAllText(element("banners")).includes("Wait for or stop the active run before running /clear."), "expected busy guard for /clear while running");
  await reloaded.submitPrompt("/archive");
  assert(collectAllText(element("banners")).includes("Wait for or stop the active run before running /archive."), "expected busy guard for /archive while running");
  reloaded.setStatus("idle");

  // 38. Archive/unarchive workflow, archived filter toggle, and local status/help/route slash commands.
  const archCalls = [];
  let archivedSet = new Set();
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    const method = options.method || "GET";
    archCalls.push({ u, method });
    if (u === "/session/ses_1/archive" && method === "POST") {
      archivedSet.add("ses_1");
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ id: "ses_1", archived: true }) };
    }
    if (u === "/session/ses_1/unarchive" && method === "POST") {
      archivedSet.delete("ses_1");
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ id: "ses_1", archived: false }) };
    }
    if (u === "/session?limit=40&archived=true") {
      const list = archivedSet.has("ses_1")
        ? [{ id: "ses_1", title: "One", agent: "build", status: "idle", archived: true }]
        : [];
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => list };
    }
    if (u === "/session?limit=40" || u === "/session") {
      const list = [];
      if (!archivedSet.has("ses_1")) list.push({ id: "ses_1", title: "One", agent: "build", status: "idle", archived: false });
      list.push({ id: "ses_2", title: "Two", agent: "build", status: "idle", archived: false });
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => list };
    }
    if (u === "/session/ses_1") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ id: "ses_1", title: "One", agent: "build", status: "idle", archived: archivedSet.has("ses_1") }) };
    }
    if (u === "/session/ses_2") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ id: "ses_2", title: "Two", agent: "build", status: "idle", archived: false }) };
    }
    if (u.includes("/message") || u.includes("/usage")) {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => (u.includes("/message") ? [] : { inputTokens: 0, outputTokens: 0, costUsd: 0 }) };
    }
    return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({}) };
  };
  await reloaded.loadSessions();
  await reloaded.selectSession("ses_1");
  assert(element("archive-session").textContent === "Archive", "active session must show Archive button");

  await reloaded.submitPrompt("/status");
  assert(collectAllText(element("banners")).includes("Session ses_1"), "expected /status banner for ses_1");
  await reloaded.submitPrompt("/help");
  assert(collectAllText(element("banners")).includes("/archive") && collectAllText(element("banners")).includes("/usage"), "expected /help command summary");

  await reloaded.submitPrompt("/archive");
  assert(archCalls.some((c) => c.u === "/session/ses_1/archive" && c.method === "POST"), "expected POST /session/ses_1/archive");
  assert(reloaded.state.current === "ses_2", "archiving ses_1 should select next active session ses_2, got " + reloaded.state.current);
  assert(collectAllText(element("banners")).includes("Archived session ses_1."), "expected archive confirmation banner");

  element("show-archived").checked = true;
  element("show-archived").dispatchEvent("change", {});
  await new Promise((r) => setTimeout(r, 0));
  assert(archCalls.some((c) => c.u === "/session?limit=40&archived=true"), "expected show-archived toggle to query ?archived=true");
  const railText = collectAllText(element("session-list"));
  assert(railText.includes("One") && railText.includes("archived"), "expected archived ses_1 in rail: " + railText);

  await reloaded.selectSession("ses_1");
  assert(element("archive-session").textContent === "Unarchive", "archived session must flip header action to Unarchive");
  await reloaded.submitPrompt("/unarchive");
  assert(archCalls.some((c) => c.u === "/session/ses_1/unarchive" && c.method === "POST"), "expected POST /session/ses_1/unarchive");
  element("show-archived").checked = false;
  element("show-archived").dispatchEvent("change", {});
  await new Promise((r) => setTimeout(r, 0));

  globalThis.location.hash = "#/";
  await reloaded.submitPrompt("/usage");
  assert(globalThis.location.hash === "#/usage", "expected /usage slash command to navigate to #/usage");
  assert(!archCalls.some((c) => c.u.includes("/command")), "local /status, /help, /archive, /unarchive, and /usage must not hit /command");

  // 39. #/usage renders rolling 5h/7d quota windows, caps/unlimited labels, reset countdowns, and provider breakdown.
  const quotaCalls = [];
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    quotaCalls.push(u);
    if (u === "/session/status") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ ses_u1: "idle", ses_u2: "busy" }) };
    }
    if (u === "/session?limit=40") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [
          { id: "ses_u1", title: "Alpha", agent: "build", status: "idle" },
          { id: "ses_u2", title: "Beta", agent: "build", status: "busy" },
        ],
      };
    }
    if (u === "/session/usage?limit=40") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({
          ses_u1: { sessionID: "ses_u1", inputTokens: 1000, outputTokens: 250, costUsd: 0.125 },
          ses_u2: { sessionID: "ses_u2", inputTokens: 500, outputTokens: 100, costUsd: 0.05 },
        }),
      };
    }
    if (u === "/stats/quota") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({
          project_scope: false,
          windows: {
            window_5h: {
              turns: 4, turns_cap: 20, turns_remaining: 16,
              tokens: 1500, tokens_cap: 100000, tokens_remaining: 98500,
              input: 1000, output: 500, cache_read: 200, cost: 0.1234,
              resets_in_ms: 5400000,
              providers: [
                { provider: "openai", turns: 4, tokens: 1500, input: 1000, output: 500, cache_read: 200, cost: 0.1234, resets_in_ms: 5400000 },
              ],
            },
            window_7d: {
              turns: 12, turns_cap: null, turns_remaining: null,
              tokens: 9000, tokens_cap: null, tokens_remaining: null,
              input: 6000, output: 3000, cache_read: 500, cost: 0.85,
              resets_in_ms: 90000000,
              providers: [
                { provider: "anthropic", turns: 8, tokens: 7500, input: 5000, output: 2500, cache_read: 300, cost: 0.7266, resets_in_ms: 90000000 },
              ],
            },
          },
          caps: {
            budget_usd: null,
            window_5h_tokens: 100000,
            weekly_tokens: null,
            window_5h_turns: 20,
            weekly_turns: null,
          },
        }),
      };
    }
    return origFetch(url, options);
  };
  globalThis.location.hash = "#/usage";
  await reloaded.route();
  assert(quotaCalls.filter((u) => u === "/stats/quota").length === 1, "expected 1 GET /stats/quota call");
  assert(quotaCalls.filter((u) => u === "/session/usage?limit=40").length === 1, "expected 1 GET /session/usage?limit=40 call");
  const quotaPageText = collectAllText(element("page"));
  assert(quotaPageText.includes("Rolling Quota Windows (5h / 7d)"), "expected rolling quota section heading: " + quotaPageText);
  assert(quotaPageText.includes("4 / 20 turns (16 remaining)"), "expected 5h turns cap summary: " + quotaPageText);
  assert(
    quotaPageText.includes((1500).toLocaleString() + " / " + (100000).toLocaleString() + " tokens (" + (98500).toLocaleString() + " remaining)"),
    "expected 5h tokens cap summary: " + quotaPageText
  );
  assert(quotaPageText.includes("resets in 1h 30m"), "expected 5h reset countdown: " + quotaPageText);
  assert(quotaPageText.includes("12 turns (unlimited)"), "expected unlimited 7d turns label: " + quotaPageText);
  assert(quotaPageText.includes("no cap set"), "expected no cap set budget label: " + quotaPageText);
  assert(quotaPageText.includes("resets in 1d 1h"), "expected 7d reset countdown: " + quotaPageText);
  assert(quotaPageText.includes("openai") && quotaPageText.includes("anthropic"), "expected provider breakdown rows: " + quotaPageText);
  assert(quotaPageText.includes("$0.1234") && quotaPageText.includes("$0.7266"), "expected provider cost rows: " + quotaPageText);
  assert(quotaPageText.includes("$0.1750") && quotaPageText.includes("Alpha") && quotaPageText.includes("Beta"), "expected session rows intact: " + quotaPageText);
  assert(!quotaPageText.includes("has no day-bucketed usage endpoint"), "stale summary note must stay removed");
  assert(
    quotaPageText.indexOf("Rolling Quota Windows (5h / 7d)") < quotaPageText.indexOf("Project sessions (latest 40)"),
    "rolling quota section must appear above project session totals"
  );

  // 40. #/usage cleanly falls back when /stats/quota fails (returns null) without breaking session usage view.
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    if (u === "/stats/quota") {
      return {
        ok: false, status: 404, statusText: "Not Found",
        headers: { get: () => "application/json" },
        text: async () => "{\"error\":\"not found\"}",
      };
    }
    if (u === "/session/status") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => ({ ses_u1: "idle", ses_u2: "busy" }) };
    }
    if (u === "/session?limit=40") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => [
          { id: "ses_u1", title: "Alpha", agent: "build", status: "idle" },
          { id: "ses_u2", title: "Beta", agent: "build", status: "busy" },
        ],
      };
    }
    if (u === "/session/usage?limit=40") {
      return {
        ok: true, status: 200, headers: { get: () => "application/json" },
        json: async () => ({
          ses_u1: { sessionID: "ses_u1", inputTokens: 1000, outputTokens: 250, costUsd: 0.125 },
          ses_u2: { sessionID: "ses_u2", inputTokens: 500, outputTokens: 100, costUsd: 0.05 },
        }),
      };
    }
    return origFetch(url, options);
  };
  await reloaded.route();
  const fallbackUsageText = collectAllText(element("page"));
  assert(!fallbackUsageText.includes("Could not load this page"), "quota endpoint failure must not break #/usage: " + fallbackUsageText);
  assert(fallbackUsageText.includes("Rolling Quota Windows (5h / 7d)") && fallbackUsageText.includes("unavailable"),
    "expected honest note when /stats/quota returns null: " + fallbackUsageText);
  assert(fallbackUsageText.includes("$0.1750") && fallbackUsageText.includes("Alpha"), "expected session totals after quota fallback");

  // 41. session.error with quota_exceeded / budget_exceeded shows actionable banner navigating to #/usage, and /quota routes to #/usage.
  globalThis.fetch = async (url, options = {}) => {
    const u = String(url);
    if (u === "/session/ses_1/message") {
      return { ok: true, status: 200, headers: { get: () => "application/json" }, json: async () => [] };
    }
    return origFetch(url, options);
  };
  reloaded.state.current = "ses_1";
  globalThis.location.hash = "#/session/ses_1";
  element("banners").replaceChildren();
  await reloaded.handleSseMessage(JSON.stringify({
    type: "session.error",
    sessionID: "ses_1",
    code: "quota_exceeded",
    error: "quota exceeded: 5h rolling turn quota reached (5/5 turns; resets in 2h)",
  }));
  const quotaBannerText = collectAllText(element("banners"));
  assert(quotaBannerText.includes("Quota exceeded: 5h rolling turn quota reached"), "expected quota exceeded banner, got: " + quotaBannerText);
  const viewUsageBtn = collectTags(element("banners"), "button").find((b) => b.textContent === "View usage");
  assert(Boolean(viewUsageBtn), "expected View usage button on quota_exceeded banner");
  viewUsageBtn.dispatchEvent("click", {});
  assert(globalThis.location.hash === "#/usage", "clicking View usage must navigate to #/usage, got: " + globalThis.location.hash);

  globalThis.location.hash = "#/session/ses_1";
  element("banners").replaceChildren();
  await reloaded.handleSseMessage(JSON.stringify({
    type: "session.error",
    sessionID: "ses_1",
    code: "budget_exceeded",
    error: "budget exceeded",
  }));
  const budgetBannerText = collectAllText(element("banners"));
  assert(budgetBannerText.includes("Budget exceeded"), "expected budget exceeded banner, got: " + budgetBannerText);
  const budgetUsageBtn = collectTags(element("banners"), "button").find((b) => b.textContent === "View usage");
  assert(Boolean(budgetUsageBtn), "expected View usage button on budget_exceeded banner");
  budgetUsageBtn.dispatchEvent("click", {});
  assert(globalThis.location.hash === "#/usage", "clicking View usage on budget banner must navigate to #/usage");

  globalThis.location.hash = "#/";
  await reloaded.submitPrompt("/quota");
  assert(globalThis.location.hash === "#/usage", "expected /quota slash command to navigate to #/usage");

  if (origNavDesc) Object.defineProperty(globalThis, "navigator", origNavDesc);
  else delete globalThis.navigator;
  globalThis.fetch = origFetch;
  globalThis.setTimeout = origSetTimeout;
})().catch((err) => {
  console.error(err);
  process.exit(1);
});
"###;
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
        let first = index_html_decompressed();
        let second = index_html_decompressed();
        assert_eq!(first, INDEX_HTML);
        assert!(std::ptr::eq(first, second));
    }

    #[test]
    fn precomputed_csp_hashes_match_decompressed_index_html() {
        let html = index_html_decompressed();
        assert_eq!(INDEX_HTML_STYLE_SHA256_B64.len(), 44);
        assert_eq!(INDEX_HTML_SCRIPT_SHA256_B64.len(), 44);
        assert_eq!(
            INDEX_HTML_STYLE_CSP,
            format!("'sha256-{INDEX_HTML_STYLE_SHA256_B64}'")
        );
        assert_eq!(
            INDEX_HTML_SCRIPT_CSP,
            format!("'sha256-{INDEX_HTML_SCRIPT_SHA256_B64}'")
        );

        let meta_line = html
            .lines()
            .find(|l| l.contains("http-equiv=\"Content-Security-Policy\""))
            .expect("<meta http-equiv=\"Content-Security-Policy\">");
        assert!(
            meta_line.contains(&format!("style-src 'self' {INDEX_HTML_STYLE_CSP}")),
            "expected precomputed style hash {INDEX_HTML_STYLE_CSP} in {meta_line}"
        );
        assert!(
            meta_line.contains(&format!("script-src 'self' {INDEX_HTML_SCRIPT_CSP}")),
            "expected precomputed script hash {INDEX_HTML_SCRIPT_CSP} in {meta_line}"
        );
    }
}
