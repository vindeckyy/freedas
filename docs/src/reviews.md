# Pull request reviews

Two review paths share the same engine:

- **Local**: `/review` in the TUI, reviewing uncommitted changes, a commit, a branch, or a PR.
- **Hosted**: the GitHub App service `freedas-review`, which posts inline comments and a check run on pull requests in a workspace.

## Local review

```
/review              # uncommitted changes (tracked diff + untracked files)
/review <sha>        # a commit
/review <branch>     # branch diff against HEAD
/review <number>     # PR via `gh pr diff`, else the GitHub API with a stored token
```

The engine gathers the diff, asks the review agent for a JSON array of
findings (`file`, `line`, `severity`, `confidence`, `title`, `body`), and
validates each file/line against the diff. Severities:
`blocker|high|medium|low|nit`. Hosted reviews also read full file context
around each hunk. `/standards-review` returns an over-engineering delete list;
`/ui-review` reports UI/UX findings; the `*-audit` variants scan the whole
repository.

## Hosted reviews

The control plane receives `POST /github/webhook`, verifies the
`X-Hub-Signature-256` HMAC against `FREEDAS_GITHUB_WEBHOOK_SECRET`, records
the delivery for replay protection, applies the workspace's review policy
(filters, drafts, `automatic`), and writes a `reviews` row as `queued` (or
`skipped` when filtered out). Dedupe is a unique index on `(workspace_id,
repo, pr_number, head_sha)`: a `synchronize` event for an unchanged head does
not double-bill.

`freedas-review` leases `queued` rows with `UPDATE ... SET status='running'
... RETURNING` (one per `--concurrency`, default 4), then:

1. Mint a repository-scoped installation token for the App (`--github-app-id`, `--github-private-key-path`), requesting only `contents:read`, `pull_requests:write`, and `checks:write`.
2. Fetch the PR diff at the queued `head_sha` (validated as a 40- or 64-hex object id, so a malformed row fails closed) using the configured API base (`--github-api-base` / `FREEDAS_GITHUB_API_BASE`, default `https://api.github.com`) for both the pull and compare calls. When the pinned diff cannot be fetched the review fails (retryable) rather than silently reviewing the floating head.
3. Run the review agent against a local checkout under `FREEDAS_REVIEW_CHECKOUT_DIR` via `FREEDAS_GATEWAY_URL` (`FREEDAS_GATEWAY_TOKEN` or `FREEDAS_TOKEN`, model `FREEDAS_REVIEW_MODEL` defaulting to `freedas/auto`), including full file sections, custom rules, context files, and linked repositories (cloned with `-c core.symlinks=false` and `-c protocol.file.allow=never`; file reads reject symlinks and HTTP/subprocess reads are size- and timeout-bounded).
4. Post the review (inline comments plus summary, redacting secrets in inline and fallback review comments), a `freedas/review` check run, and an optional reviewer request or auto-approval when thresholds pass.
5. Mark `completed` (with findings, confidence, risk, and summary) or `failed` (retrying retryable errors up to 2 retries; configuration errors wait backoff without spending retries).

Review records store metadata and findings (findings are posted to GitHub);
the diff and transcript are never stored.

## Review policy

`GET/PATCH /reviews/config` holds per-workspace policy:

```jsonc
{
  "automatic": "opened",          // never | opened | pushes | all
  "includeDrafts": false,
  "strictness": "medium",         // low | medium | high
  "filters": [],
  "customRules": [],
  "contextFiles": [],
  "linkedRepositories": [],
  "summary": {},
  "statusCheck": null,
  "autoApprove": null
}
```

Strictness: `low` reports everything including nits; `medium` drops nits;
`high` only posts findings with `confidence >= 3` and severity `high` or
`blocker`. The `freedas/review` check-run conclusion is `failure` when any
`blocker` or `high` finding remains after strictness filtering, and `success`
otherwise. `autoApprove` gates the `APPROVE` review on minimum confidence and
maximum risk. Auto-approval requires *both* thresholds to be set explicitly
(a partial policy never approves) and never fires while a `blocker` or `high`
finding remains. Finding titles, bodies, suggestions, and the summary pass
through the redactor before they are posted or stored.

## Running the worker

```bash
DATABASE_URL=postgres://... freedas-review \
  --control-url http://127.0.0.1:8080 \
  --github-app-id 123456 \
  --github-private-key-path /secrets/app.pem \
  --webhook-secret <secret> \
  --gateway-url http://127.0.0.1:8081 \
  --concurrency 4
```

`--github-app-id`, `--github-private-key-path`, `--webhook-secret`, and
`--gateway-url` are all required; the worker refuses to start without them.
