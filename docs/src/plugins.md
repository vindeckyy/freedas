# Plugins

Plugins extend Freedas with lifecycle hooks. Three runtimes are supported:
WASM, JavaScript/TypeScript, and process sidecars.

## Formats

- **WASM** (`.wasm`) - runs in a cached wasmtime engine store with no WASI and no host imports. It cannot read the filesystem, open sockets, or see the environment; modules are capped at `32 MiB`, and each call is bounded by a fuel budget and a 64 MiB linear-memory cap.
- **JS/TS** (`.js`, `.ts`, `.mjs`, `.cjs`) - runs in QuickJS with only the stubbed `freedas` global, a `4 MiB` source cap, a 64 MiB memory cap, and a 2-second wall-clock limit per call. No Node.js APIs or native addons.
- **Process** - an executable speaking JSON-RPC over stdio (`128 MiB` binary cap, `4 MiB` response line cap, Unix process-group isolation). It is trusted code: it runs only after its file hash is recorded in `<data>/trusted_plugins.json`, which requires `FREEDAS_PLUGIN_TRUST=1` on first load and again whenever the file changes. The process gets a cleared environment plus a small allowlist (`PATH`, `HOME`, `USER`, `LOGNAME`, `LANG`, `LC_ALL`, `LC_CTYPE`, `TMPDIR`, `TERM`, `SYSTEMROOT`, `COMSPEC`) and a 5-second handshake.

## Discovery

A plugin lives in `<project>/.freedas/plugins/` or
`~/.config/freedas/plugins/` as a `.wasm`/`.js`/`.ts`/`.mjs`/`.cjs` file, a
directory containing one, or a `freedas-plugin.json` manifest naming the
entry file (plus npm packages in `~/.local/share/freedas/plugins/`; symlinks
are skipped during directory scans and manifests are capped at `1 MiB`). Every
WASM, JS, or process entry file is read once up to its runtime byte cap, hashed
in memory, hash-verified against `<data>/trusted_plugins.json`
(`FREEDAS_PLUGIN_TRUST=1`) before executing those verified bytes (closing
check-to-use TOCTOU gaps), and pruned by path components on removal;
`FREEDAS_PLUGIN_TRUST_FILE` relocates the trust store for CI isolation. When
`plugin` entries are configured, discovery of configured local path entries
requires `FREEDAS_TRUST_PROJECT_CODE=1` or hash approval.

The `plugin` config key enables plugins:

```jsonc
{
  "plugin": [
    "@acme/freedas-plugin",                          // npm package
    "./plugins/company-auth.wasm",                   // local file
    ["./plugins/reviewer.ts", { "strict": true }],   // path + options tuple
    { "package": "./plugins/reviewer", "options": {} }
  ]
}
```

Local relative paths resolve against `<project>/.freedas/`, then
`~/.config/freedas/`, then `<project>/`. npm names are validated by package
segment (rejecting traversal segments), resolved through
`https://registry.npmjs.org` (override `FREEDAS_NPM_REGISTRY` for a mirror),
integrity-checked, and extracted under bounded tarball (`32 MiB`) and unpacked
(`64 MiB` / `4,096` entry) caps to
`~/.local/share/freedas/plugins/<name>@<version>/`. The package's `freedas` field
names the entry point.

## Hooks

Available hooks: `session.start`, `session.end`, `prompt`, `tool.before`,
`tool.after`, `model.request`, `model.response`, `permission.ask`,
`gate.result`.

A hook receives a JSON payload and may return JSON; the host validates the
result. Errors are logged; a plugin that fails three hooks in a row is
disabled for the rest of the session. Failures on `permission.ask`,
`tool.before`, or `gate.result`, or on a manifest with `"required": true`,
fail closed by returning an error. Hooks run in plugin load order.

## CLI

```bash
freedas plugin <module>          # install an npm package or local file into project config
freedas plugin <module> --global # write the spec to the global config
freedas plugin list              # specs currently configured
freedas plugin remove <name>     # remove spec and installed package dir
freedas plugin update [name]     # refresh installed npm plugin(s)
```

`plugin <module>` downloads and verifies npm packages (or checks that a local
path exists), then appends the spec to `.freedas/freedas.json` (or the global
file with `--global`). `plugin update` refuses downgrades unless
`FREEDAS_PLUGIN_ALLOW_DOWNGRADE=1` is set and requires `FREEDAS_PLUGIN_TRUST=1`
when an upstream version changes.

## Trust and safety summary

- WASM has no ambient capabilities.
- JS has a memory and time cap and only the stubbed `freedas` global.
- Process plugins are the only runtime with real OS access. All runtimes
  verify entry file hashes against `<data>/trusted_plugins.json`
  (`FREEDAS_PLUGIN_TRUST=1`) and re-check them whenever the file changes.
