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
freedas mcp add local -- npx -y @acme/mcp-server
```

Both forms write the `mcp` map into the project `.freedas/freedas.json`.
MCP servers fail closed until approved by SHA-256 config hash in
`<data>/trusted_mcp.json` (or `FREEDAS_MCP_TRUST=1`, `trust_project_code`, or
`FREEDAS_TRUST_PROJECT_CODE=1`), and changing command, URL, or headers
requires re-approval; project-layer config never starts or dials an unapproved
server. Remote HTTP URLs must use `https://` (`http://` is permitted only for
loopback hosts `127.0.0.1`, `::1`, and `localhost`).

## Manage

```bash
freedas mcp list            # name, state, tool/prompt counts
freedas mcp auth <name>     # OAuth for remote, else store a token
freedas mcp logout <name>   # remove stored credentials
freedas mcp debug <name>    # connect, list tools and prompts, last error
```

`mcp auth` runs the OAuth flow (protected-resource and authorization-server
discovery, PKCE, loopback redirect, or device/manual flows when supported) and
stores the tokens as `mcp-<name>` / `mcp-<name>-refresh` credentials. If OAuth
is unavailable it falls back to a token prompt; `MCP_<NAME>_TOKEN` supplies one
non-interactively.

`mcp debug` prints the handshake result, the tool list, and the prompt list,
never credentials.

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
