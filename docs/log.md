# Log

## 2026-12-03
- Built from the Python token analysis in the same session. Report matches it (295M weighted tokens over 7 days, cache reads 65%). Status line takes 40 ms on an 83 MB transcript. Set as `statusLine` in `~/.claude/settings.json`.
- Pushed to public repo github.com/danielamram/tokmeter.
- Made public.
- Status line showed 0 in live sessions: Remote Control sessions write no local transcript. Switched it to read `context_window.current_usage` and `cost.total_cost_usd` from the status-line input; dropped the turn count.
- Added MIT LICENSE; report now shortens project names using $HOME instead of a hard-coded `-Users-daniel`.
- Red status hint now says `/handoff?`, pointing at the new `/handoff` skill (`~/.claude/skills/handoff`), which writes a vault note a fresh session continues from.

## 2026-12-14
- Status line now starts with the model name (`Opus 5.5 · ctx 64k · $0.59`). Checked "wrong data" against transcripts: context and cost match Claude Code's input. Remote Control sessions now do write transcripts.
- Status line adds plan usage from `rate_limits` (`· 5h 36% · 7d 26%`), shown only when Claude Code sends it (subscriptions). The dollar figure stays: it is API list price, not what the Max plan bills.
- Plan usage now drawn as 10-cell bars with half cells (`5h ███▌░░░░░░ · 7d ██▌░░░░░░░`) instead of percentages.
- Gentler status line: soft grey text, thin-line bars (`━━━╸──────`), colour only on the bar fill (sage, amber, rose).
- Notes corrected: Opus cache read is $0.40/1M (the $25 red line is about 6M weighted tokens, not 10M); Remote Control sessions now write transcripts.
- Context shown as a bar of `context_window.used_percentage` (Claude Code's share before autocompact, which is now `auto`, about 400k) instead of `ctx 71k`; 5h bar followed by time to reset (`2h40`, `40m`). Ideas from ccstatusline and ccusage.
- Relayout: `Opus 5.5  ━╸────  $2.16    5h ━━╸─── ↻56m  7d ━╸────`. No `·` separators, 6-cell bars, dim cost.
- Reset time reads `51m left`; the `↻` mark looked like a bug.
- Handoff trigger switched to context 50% ($25 kept as backstop); amber at context 40%. Status line no longer uses `current_usage`.

## 2026-12-17

- Status line shows the context size in tokens after the context bar.
