# tokmeter

Shows where your Claude Code tokens go. It has two parts:

- **A report** built from the session transcripts in `~/.claude/projects`. It shows the share of cost by token kind, by model and by project, and lists your most expensive sessions.
- **A status line** for Claude Code that shows the model, how full the context is before autocompact, the session's cost at API prices, and the plan's 5-hour and 7-day usage as thin bars, with the time left until the 5-hour window resets. It suggests a handoff when the context is half full, the point where starting a fresh session is usually cheaper.

## Install

```sh
cargo install --git https://github.com/danielamram/tokmeter
```

## Report

```sh
tokmeter        # last 7 days
tokmeter 30     # last 30 days
```

```
Last 7 days: 238 sessions, 375 files
Cost: 295M weighted tokens (input 1, cache read 0.1, cache write 1.25, output 5)

  cache read  1932.2M tok    65%
  cache write  55.4M tok    23%
  output        6.6M tok    11%
  input         0.0M tok     0%
  subagents 9%, turns over 200k context 63%, over 300k 43%

By model
   74.7%  claude-opus-5-5
   ...

Top sessions
   13.6%   1482 turns  peak  745k  Do I have an any reverse engineering for reels?
   ...
  top 5 = 44%, top 10 = 58%, 90th percentile session = 3M
```

Cost is measured in **weighted tokens**. One uncached input token counts as 1, a cache read as 0.1, a cache write as 1.25 and an output token as 5. Those weights roughly follow API prices. The report can be useful on a subscription too, because it shows which sessions used the most.

Usage is deduplicated by message id, because Claude Code writes a message's usage again on each of its content lines.

## Status line

Add this to `~/.claude/settings.json`:

```json
"statusLine": { "type": "command", "command": "~/.cargo/bin/tokmeter statusline" }
```

It prints `Opus 5.5  ━╸────  $2.16    5h ━━╸─── 51m left  7d ━╸────`, using the numbers Claude Code passes on stdin (`context_window.used_percentage`, `cost.total_cost_usd` and `rate_limits`). Text is soft grey; the bar fill carries the state:

- sage normally
- amber when context passes 40% or plan usage passes 80%
- rose with "/handoff?" when context passes 50% (or, as a backstop, the session passes $25 at API prices), a reminder to write a handoff note and continue in a fresh session; rose without the hint when plan usage passes 95%

To change the thresholds, edit `WARN_CTX` and `WARN_USD` in `src/main.rs`.

## Limits

- The report only sees sessions that write a transcript to `~/.claude/projects`. Remote Control sessions do, as of 2026-12-14.
- Project names are rebuilt from Claude Code's folder names, in which `/` and `.` both became `-`. A name with a real `-` or `.` in it shows as `/`. For example, `~/.claude-mem` shows as `~//claude/mem`.

## License

MIT. See [LICENSE](LICENSE).
