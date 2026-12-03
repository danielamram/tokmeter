# tokmeter

A small Rust CLI that shows where Claude Code tokens go, read from the transcripts in `~/.claude/projects`.

- **State (2026-12-03):** v0.1 built and installed (`cargo install --path .` → `~/.cargo/bin/tokmeter`); wired as the Claude Code status line.
- **Commands:** `tokmeter [days]` prints a report (default 7 days): cost share by token kind, by model, by project, top sessions. `tokmeter statusline` reads Claude Code's status-line JSON on stdin and prints `ctx 143k · 595 turns · 29.0M`.
- **Cost unit:** weighted tokens: input 1, cache read 0.1, cache write 1.25, output 5. Not dollars.
- **Layout:** everything is in `src/main.rs`.
- Pages: [decisions](decisions.md), [rejected](rejected.md), [open items](open-items.md), [log](log.md).
