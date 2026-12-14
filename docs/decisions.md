# Decisions

- **2026-12-03: Report in weighted tokens, status line in dollars.** The report reads transcripts, which carry token counts only; the weights roughly match relative API prices. The status line uses the cost and context Claude Code passes it. This was first chosen because Remote Control sessions kept no transcript; they do as of 2026-12-14, and Claude Code's numbers match the transcripts, so it stays: no transcript reread on every render.
- **2026-12-14: Status line colours.** Soft grey text (#969696), dim separators; only the fill of the 5h/7d thin-line bars carries state: sage normally, amber when context passes 200k (autocompact is at 300k) or plan usage passes 80%, rose with "/handoff?" past $25 at API prices or 95% plan usage. Replaced the 2026-12-03 whole-line bright green/yellow/red, which Daniel found too loud.
- **2026-12-03: Assistant usage is deduplicated by message id** (falling back to request id), because one message's usage repeats on every content line.
