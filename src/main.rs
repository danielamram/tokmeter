//! tokmeter: where Claude Code tokens go, read from ~/.claude/projects transcripts.
//!
//! `tokmeter [days]`      report for the last N days (default 7)
//! `tokmeter statusline`  one-line meter for Claude Code's status line (JSON on stdin)
//!                        shows model, context size, plan usage (5h, 7d) and the session's API-equivalent cost
//!
//! Cost is in weighted tokens: input 1, cache read 0.1, cache write 1.25, output 5.

use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{env, fs};

/// Context (share of the window before autocompact, about 400k) above this turns
/// the bars rose with "/handoff?": every turn rereads the whole context, and 63% of
/// the week to 2026-12-03 was spent on turns over 200k. Amber from WARN_CTX.
const HANDOFF_CTX: f64 = 50.0;
const WARN_CTX: f64 = 40.0;
/// Backstop: a session above this API-equivalent cost also suggests a handoff.
/// About 6M weighted tokens at Opus 5.5 prices ($4 in, $0.40 cache read, $5 cache
/// write, $20 out per 1M).
const WARN_USD: f64 = 25.0;
/// Plan usage (5h or 7d) above these turns the bars amber, then rose.
const WARN_PLAN: f64 = 80.0;
const WARN_PLAN_HIGH: f64 = 95.0;

#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: Option<String>,
    #[serde(rename = "requestId")]
    request_id: Option<String>,
    message: Option<Msg>,
}

#[derive(Deserialize)]
struct Msg {
    id: Option<String>,
    model: Option<String>,
    usage: Option<Usage>,
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(default)]
struct Usage {
    input_tokens: u64,
    cache_read_input_tokens: u64,
    cache_creation_input_tokens: u64,
    output_tokens: u64,
}

impl Usage {
    fn cost(&self) -> f64 {
        self.input_tokens as f64
            + 0.1 * self.cache_read_input_tokens as f64
            + 1.25 * self.cache_creation_input_tokens as f64
            + 5.0 * self.output_tokens as f64
    }
    fn context(&self) -> u64 {
        self.input_tokens + self.cache_read_input_tokens + self.cache_creation_input_tokens
    }
}

/// One assistant turn with usage, deduplicated by message id.
struct Turn {
    usage: Usage,
    model: String,
}

/// Calls `f` for every new assistant turn in `path`; returns the first plain user message.
fn scan(path: &Path, seen: &mut HashSet<String>, mut f: impl FnMut(Turn)) -> String {
    let mut first = String::new();
    let Ok(file) = fs::File::open(path) else { return first };
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        if first.is_empty() && line.contains(r#""type":"user""#) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) {
                if let Some(s) = v["message"]["content"].as_str() {
                    if !s.starts_with('<') {
                        first = s.chars().take(60).collect::<String>().replace('\n', " ");
                    }
                }
            }
            continue;
        }
        if !line.contains(r#""usage""#) {
            continue;
        }
        let Ok(l) = serde_json::from_str::<Line>(&line) else { continue };
        if l.kind.as_deref() != Some("assistant") {
            continue;
        }
        let Some(m) = l.message else { continue };
        let Some(usage) = m.usage else { continue };
        let Some(id) = m.id.or(l.request_id) else { continue };
        if !seen.insert(id) {
            continue;
        }
        f(Turn { usage, model: m.model.unwrap_or_else(|| "?".into()) });
    }
    first
}

fn jsonl_files(dir: &Path, since: SystemTime, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            jsonl_files(&p, since, out);
        } else if p.extension().is_some_and(|x| x == "jsonl")
            && e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t > since)
        {
            out.push(p);
        }
    }
}

#[derive(Default)]
struct Session {
    project: String,
    first: String,
    cost: f64,
    turns: u64,
    max_ctx: u64,
}

fn report(days: u64) {
    let home = env::var("HOME").unwrap();
    let root = PathBuf::from(&home).join(".claude/projects");
    // Claude Code names project folders after the path with '/' and '.' as '-'.
    let home_dir = home.replace(['/', '.'], "-");
    let since = SystemTime::now() - Duration::from_secs(days * 86400);
    let mut files = Vec::new();
    jsonl_files(&root, since, &mut files);

    let mut seen = HashSet::new();
    let mut sessions: HashMap<String, Session> = HashMap::new();
    let mut models: HashMap<String, f64> = HashMap::new();
    let (mut t, mut sub_cost, mut big200, mut big300) = (Usage::default(), 0.0, 0.0, 0.0);

    for f in &files {
        let rel = f.strip_prefix(&root).unwrap();
        let parts: Vec<_> = rel.iter().map(|s| s.to_string_lossy().into_owned()).collect();
        let is_sub = parts.iter().any(|p| p == "subagents");
        // <project>/<sid>.jsonl or <project>/<sid>/subagents/<agent>.jsonl
        let sid = if is_sub { parts[1].clone() } else { parts[1].trim_end_matches(".jsonl").into() };
        let s = sessions.entry(sid).or_default();
        s.project = parts[0].clone();
        let first = scan(f, &mut seen, |turn| {
            let c = turn.usage.cost();
            let ctx = turn.usage.context();
            s.cost += c;
            s.turns += 1;
            s.max_ctx = s.max_ctx.max(ctx);
            *models.entry(turn.model).or_default() += c;
            t.input_tokens += turn.usage.input_tokens;
            t.cache_read_input_tokens += turn.usage.cache_read_input_tokens;
            t.cache_creation_input_tokens += turn.usage.cache_creation_input_tokens;
            t.output_tokens += turn.usage.output_tokens;
            if is_sub { sub_cost += c }
            if ctx > 200_000 { big200 += c }
            if ctx > 300_000 { big300 += c }
        });
        if !is_sub && s.first.is_empty() {
            s.first = first;
        }
    }

    let total = t.cost();
    if total == 0.0 {
        println!("no usage in the last {days} days");
        return;
    }
    let pct = |c: f64| 100.0 * c / total;
    let m = |n: u64| n as f64 / 1e6;
    println!("Last {days} days: {} sessions, {} files", sessions.len(), files.len());
    println!("Cost: {:.0}M weighted tokens (input 1, cache read 0.1, cache write 1.25, output 5)\n", total / 1e6);
    println!(
        "  cache read  {:5.1}M tok  {:4.0}%\n  cache write {:5.1}M tok  {:4.0}%\n  output      {:5.1}M tok  {:4.0}%\n  input       {:5.1}M tok  {:4.0}%",
        m(t.cache_read_input_tokens), pct(0.1 * t.cache_read_input_tokens as f64),
        m(t.cache_creation_input_tokens), pct(1.25 * t.cache_creation_input_tokens as f64),
        m(t.output_tokens), pct(5.0 * t.output_tokens as f64),
        m(t.input_tokens), pct(t.input_tokens as f64),
    );
    println!("  subagents {:.0}%, turns over 200k context {:.0}%, over 300k {:.0}%", pct(sub_cost), pct(big200), pct(big300));

    let mut by_model: Vec<_> = models.into_iter().collect();
    by_model.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("\nBy model");
    for (name, c) in by_model.iter().take(6) {
        println!("  {:5.1}%  {name}", pct(*c));
    }

    let mut by_proj: HashMap<&str, f64> = HashMap::new();
    for s in sessions.values() {
        *by_proj.entry(&s.project).or_default() += s.cost;
    }
    let mut by_proj: Vec<_> = by_proj.into_iter().collect();
    by_proj.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("\nBy project");
    for (p, c) in by_proj.iter().take(8) {
        let name = match p.strip_prefix(home_dir.as_str()) {
            Some(rest) => format!("~{}", rest.replace('-', "/")),
            None => p.replace('-', "/"),
        };
        println!("  {:5.1}%  {name}", pct(*c));
    }

    let mut top: Vec<_> = sessions.values().collect();
    top.sort_by(|a, b| b.cost.total_cmp(&a.cost));
    println!("\nTop sessions");
    for s in top.iter().take(10) {
        println!("  {:5.1}%  {:5} turns  peak {:4}k  {}", pct(s.cost), s.turns, s.max_ctx / 1000, s.first);
    }
    let share = |n: usize| pct(top.iter().take(n).map(|s| s.cost).sum());
    let p90 = top.get(top.len() / 10).map_or(0.0, |s| s.cost);
    println!("  top 5 = {:.0}%, top 10 = {:.0}%, 90th percentile session = {:.0}M", share(5), share(10), p90 / 1e6);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct StatusInput {
    context_window: ContextWindow,
    cost: Cost,
    model: Model,
    rate_limits: Option<RateLimits>,
}
/// Plan usage, sent only on a subscription (Pro/Max).
#[derive(Deserialize)]
struct RateLimits {
    five_hour: Window,
    seven_day: Window,
}
#[derive(Deserialize)]
struct Window {
    used_percentage: f64,
    resets_at: u64,
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct Model {
    display_name: String,
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct ContextWindow {
    /// Share of the window before autocompact, as Claude Code computes it.
    used_percentage: f64,
    /// Tokens of the last request; null before the first one.
    current_usage: Option<Usage>,
}
#[derive(Deserialize, Default)]
#[serde(default)]
struct Cost {
    total_cost_usd: f64,
}

/// Reads Claude Code's status-line JSON. Uses its own numbers rather than the
/// transcript: they match it, and rereading a large transcript on every render is slow.
fn statusline() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).ok();
    let si: StatusInput = serde_json::from_str(&input).unwrap_or_default();
    let ctx = si.context_window.used_percentage;
    let usd = si.cost.total_cost_usd;

    let plan = si.rate_limits.as_ref().map_or(0.0, |r| r.five_hour.used_percentage.max(r.seven_day.used_percentage));

    // Soft truecolor: grey text, only the bar fill carries the state.
    let handoff = ctx > HANDOFF_CTX || usd > WARN_USD;
    let fill = if handoff || plan > WARN_PLAN_HIGH {
        ROSE
    } else if ctx > WARN_CTX || plan > WARN_PLAN {
        AMBER
    } else {
        SAGE
    };
    // Two groups, session then plan: 2 spaces inside a group, 4 between.
    let hint = if handoff { format!("    \x1b[38;2;{ROSE}m/handoff?") } else { String::new() };
    let model = &si.model.display_name;
    let plan = si.rate_limits.map_or(String::new(), |r| {
        format!(
            "    5h {} {} \x1b[38;2;{DIM}mleft\x1b[38;2;{TEXT}m  7d {}",
            bar(r.five_hour.used_percentage, fill),
            left(r.five_hour.resets_at),
            bar(r.seven_day.used_percentage, fill)
        )
    });
    let tokens = si.context_window.current_usage.map_or(0, |u| u.context());
    let ctx = format!("{} {}k", bar(ctx, fill), tokens / 1000);
    print!("\x1b[38;2;{TEXT}m{model}  {ctx}  \x1b[38;2;{DIM}m${usd:.2}\x1b[38;2;{TEXT}m{plan}{hint}\x1b[0m");
}

const TEXT: &str = "150;150;150"; // soft grey, about 60%
const DIM: &str = "90;90;90"; // the cost, "left" and the empty part of a bar
const SAGE: &str = "143;175;143";
const AMBER: &str = "212;166;90";
const ROSE: &str = "201;138;138";

/// Time until a plan window resets: 2h40, or 40m under an hour.
fn left(resets_at: u64) -> String {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let m = resets_at.saturating_sub(now) / 60;
    if m >= 60 { format!("{}h{:02}", m / 60, m % 60) } else { format!("{m}m") }
}

/// A 6-cell thin line, half cells for in-between values: 40% -> ━━╸───
fn bar(pct: f64, fill: &str) -> String {
    let halves = (pct.clamp(0.0, 100.0) * 12.0 / 100.0).round() as usize;
    let (full, half) = (halves / 2, halves % 2);
    format!(
        "\x1b[38;2;{fill}m{}{}\x1b[38;2;{DIM}m{}\x1b[38;2;{TEXT}m",
        "━".repeat(full),
        "╸".repeat(half),
        "─".repeat(6 - full - half)
    )
}

fn main() {
    match env::args().nth(1).as_deref() {
        Some("statusline") => statusline(),
        Some(n) => report(n.parse().expect("usage: tokmeter [days] | tokmeter statusline")),
        None => report(7),
    }
}
