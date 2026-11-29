# Memory

Freedas stores local memory in the SQLite database and recalls relevant
records into each turn. Nothing leaves the machine except what the selected
model already sees in the prompt.

## Kinds

- `fact` - stable truths about the user or project.
- `preference` - how work should be done.
- `decision` - why something is the way it is.
- `lesson` - what to do differently next time.

Scope is `project` (stored with the project id) or `user` (global).

## Recall

Before each turn, when `memory.enabled` is on:

- `memory.profile` injects a compact profile of the top 20 `user`-scope
  records.
- An FTS5 query built from the prompt returns up to `memory.recall.limit`
  (default 8) relevant records, injected as a `Memory:` block.

Embeddings are not wired to a provider yet, so recall is BM25 plus the stored
fields.

## Writes

- Explicit prompts: "remember", "from now on", "always", "never", "prefer" at
  12+ characters store a `preference` record (skipping entries with injection
  patterns or secrets).
- Lessons: a completed run whose final text contains `error` or `fail`
  stores a `lesson` record (first matching line, capped at 400 chars, refused
  if it echoes the prompt or contains secrets).
- Session distillation runs only when `memory.distill.enabled` is on, the run
  completed, and the session is not a subagent; at most 20 records per
  session, exact-duplicate text skipped.

## Import

`freedas sync --memory <file|->` parses an exported memory file (up to 500
records, 12 to 500 chars each). `##` headings map sections to kinds
(`instructions`, `preferences` → preference; `identity`, `career`,
`projects`, `general` → fact; `decisions` → decision; `lessons` → lesson;
anything else → fact). Lines like `[2026-01-31] - text` use the date as the
record's `created_at` timestamp (midnight UTC); plain lines and `- ` bullets
become records in the current section. Records land in project scope by
default (pass `--global` for user scope) with confidence 0.7.

## Manage

```bash
freedas memory list            # up to 50 records for this project and user scope
freedas memory list --global   # all projects and scopes
freedas memory show <id>       # one record with scope/kind/confidence (--global for other projects)
freedas memory forget <id>     # project records only; --global for other projects
freedas memory export          # write all records to stdout
```

`list` prints `id`, `kind`, and the text of every record, one per line: the
id is what `show` and `forget` take.

Commands are scoped to the current project by default (`show` and `forget`
refuse another project's records without `--global`), and `list`/`show`/
`export` output passes through the redactor. Deleting a record leaves a
tombstone so it is not re-distilled, re-imported, or re-added by the agent's
`memory` tool.

## Config

```jsonc
{
  "memory": {
    "enabled": true,            // recall + writes
    "profile": true,            // standing profile block
    "recall": { "limit": 8 },
    "distill": { "enabled": true }
  }
}
```

Secrets, tokens, and full file contents are never stored as memory;
`Memory::remember` and distillation refuse records when the redactor detects
a secret.
