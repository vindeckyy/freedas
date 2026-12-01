# MCP servers

Freedas connects to Model Context Protocol servers over stdio (local) or
streamable HTTP (remote), using the `rmcp` client. Tools appear to the model
as provider-safe bridge names such as `mcp_<server>__<tool>` (non-alphanumeric bytes
are escaped); prompts become slash commands `/<server>:<prompt>`.

## Configure

In `freedas.json(c)`:

```jsonc
{
  "mcp": {
    "linear": {
      "type": "remote",
      "url": "https://mcp.linear.app/mcp",
      "oauth": true,
      "headers": { "X-Team": "core" }
    },
    "local": {
      "type": "local",
      "command": ["npx", "-y", "@acme/mcp-server"],
      "cwd": ".",
      "environment": { "ACME_TOKEN": "{env:ACME_TOKEN}" },
      "timeout_ms": 30000
    }
  }
}
```

Per-server keys: `type`, `url`, `command`, `cwd`, `environment`, `headers`,
`oauth`, `disabled`, `timeout_ms` (default 30000).

Or let the CLI write the config for you:

```bash
freedas mcp add linear --url https://mcp.linear.app/mcp
freedas mcp add linear --url https://mcp.linear.app/mcp --bearer-token-env-var LINEAR_TOKEN
freedas mcp add local --env API_KEY=secret -- npx -y @acme/mcp-server
```

Both forms write the `mcp` map into the project `.freedas/freedas.json` (or
`.freedas/freedas.jsonc` when present); pass `--global` to write to the user
global config instead. For `https://` remote URLs without
`--bearer-token-env-var`, `mcp add` runs a short OAuth discovery check and
records `"oauth": true` when discovery succeeds. The server `POST /mcp` route
likewise updates `.freedas/freedas.jsonc` with JSONC-comment-preserving patches
and `0600` file permissions.

Operator-authored MCP entries in user global config (`~/.config/freedas/freedas.json(c)`)
are trusted automatically, whereas project-layer MCP entries from
`.freedas/freedas.json(c)` (or project-root `freedas.json(c)`) are
repository-controlled and fail closed until approved:

- In interactive TUI sessions, choosing **Always allow** (`[A]` / `2`) persists
  the server's SHA-256 config hash to `<data>/trusted_mcp.json`, while
  **Allow once** connects for the current run only without persisting.
- Headless runs require a matching SHA-256 hash in `<data>/trusted_mcp.json` or
  explicit opt-in via `FREEDAS_MCP_TRUST=1`, `trust_project_code`, or
  `FREEDAS_TRUST_PROJECT_CODE=1`.
- Changing a project server's command, URL, headers, or environment changes its
  SHA-256 hash and requires re-approval; unapproved project-layer servers never
  spawn or dial.

Remote HTTP URLs and OAuth authorization/device endpoints must use `https://`
(`http://` is permitted only for verified loopback hosts `127.0.0.1`, `::1`, and
`localhost`). OAuth HTTP responses are capped at `1 MiB` with connection and
request timeouts, loopback listeners tolerate `/favicon.ico` preflight requests
while waiting for the callback, both loopback and manual callbacks enforce
required CSRF `state` verification, server discovery polls enabled servers in
parallel, and stdio transports set `kill_on_drop(true)`.

## Manage

```bash
freedas mcp list [--json]     # name, state, tool/prompt counts
freedas mcp get <name> [--json]
freedas mcp remove <name> [--global]
freedas mcp auth <name>       # OAuth for remote (alias: mcp login), else token
freedas mcp logout <name>     # remove stored credentials
freedas mcp debug <name>      # connect, list tools and prompts, last error
```

`mcp auth` (and its `mcp login` alias) accepts `--oauth-client-id`,
`--oauth-client-secret`, `--scopes`, `--no-browser`, and `--device-auth`. It
runs the OAuth flow (protected-resource and authorization-server
discovery, PKCE, loopback redirect, or device/manual flows when supported) and
stores the tokens as `mcp-<name>` / `mcp-<name>-refresh` credentials. If OAuth
is unavailable it falls back to a token prompt; `MCP_<NAME>_TOKEN` supplies one
non-interactively.

`mcp remove` removes the server entry while preserving JSONC comments and
formatting. `mcp debug` prints the handshake result, the tool list, and the
prompt list (never credentials) and exits non-zero when connecting fails.
`freedas doctor` also checks whether configured stdio MCP binaries resolve on
`$PATH` or at their explicit paths.

## In a session

- Tools: provider-safe `mcp_<server>__<tool>` bridge names (non-alphanumeric
  bytes escaped, capped at provider length limits). Each call follows the
  permission action of that bridge name with the raw MCP tool name as the
  resource; add rules like
  `{ "action": "mcp_linear__*", "resource": "*", "effect": "ask" }` to prompt.
- Resources: when at least one MCP server is connected, `list_mcp_resources`,
  `list_mcp_resource_templates`, and `read_mcp_resource` let the model inspect
  and read server resources (subject to permission checks and deferred with
  bridge tools above `mcp_defer_threshold`).
- Elicitation: HTTP and stdio transports support server-initiated
  `elicitation/create` prompts routed through the session approver.
- Prompts: `/<server>:<prompt>` runs the server's prompt template.
- `/mcps` toggles individual servers for the session without editing config;
  `Alt+M` opens the same picker. `disabled: true` in config keeps a server
  connected-out until enabled.

`freedas mcp list` prints `disabled`, `connected` (when active in-process),
or `unknown`; run `freedas mcp debug <name>` to inspect connection or auth
failures. A failed call drops the cached connection so the next call tries to
connect again.
