# Stats

`freedas stats` reports local token, cost, tool, and rolling quota usage from
the SQLite `usage` table. Default output (without `--quota` or `--json`) stays
tab-separated for scripts.

```bash
freedas stats
freedas stats --days 7
freedas stats --models
freedas stats --tools
freedas stats --project /path/to/repo
freedas stats --quota
freedas stats --quota --json
freedas stats --json
```

- Default output: `provider<TAB>model<TAB>in=<n><TAB>out=<n><TAB>cost=$x.xxxx` per (provider, model) row.
- `--models` is the same grouping with 6-decimal cost; `freedas/auto` keeps its own row because that is what the router records.
- `--tools` lists tool calls and cumulative duration.
- `--project` filters to one project (path or relative name); omitted aggregates every project.
- `--quota` prints rolling 5-hour (`WINDOW_5H_MS`) and 7-day (`WINDOW_7D_MS`) totals (`turns`, `tokens`, `in`, `out`, `cache_read`, `cost`), configured cap headroom, `resets_in` countdowns when `turns > 0`, and per-provider breakdowns.
- `--json` emits JSON containing `project_usage` (or `tools` with `--tools`), and `windows` plus `caps` when `--quota` is passed.

Every model call records provider, model, input/output/cache token counts,
computed cost, and a `kind` (`primary`, `compaction`, `title`). If a provider
does not report usage, token counts are estimated.

See [Model router](./router.md) for how the recorded model is chosen and
[CLI reference](./cli.md) for the flag list.
