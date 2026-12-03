# Decisions

- **2026-12-03: Report in weighted tokens, status line in dollars.** The report reads transcripts, which carry token counts only; the weights roughly match relative API prices. The status line uses the cost Claude Code passes it, because Remote Control sessions (all of Daniel's) keep no transcript on disk, so the transcript path it gets does not exist.
- **2026-12-03: Status line colours.** Green normally; yellow when context passes 200k (autocompact is at 300k); red with "new session?" when a session passes $25 at API prices (about 10M weighted tokens at Opus 5.5 prices, cache reads being most of it). In the week to 2026-12-03 the 90th-percentile session was 3M and the ten sessions above about 7M were 58% of all spend.
- **2026-12-03: Assistant usage is deduplicated by message id** (falling back to request id), because one message's usage repeats on every content line.
