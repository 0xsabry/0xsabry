//! Generates the living GitHub profile cards in `assets/` (stats,
//! contribution topography, contribution city, SOC feed, chess board)
//! from the GitHub GraphQL API, a Python-produced SOC data file, and
//! Issue-driven chess moves.
//!
//! Commands: (none)|stats, all, cards, topo, city, soc, chess-board,
//! chess-move. With no command it regenerates only the stats cards.
//!
//! Environment:
//!   GITHUB_TOKEN     required, never printed
//!   GITHUB_USERNAME  optional, defaults to `0xsabry`
//!   ASSETS_DIR       optional output directory override. By default the
//!                    generator writes to `../assets` when run from
//!                    `profile-card/` (as CI does), otherwise `./assets`.

use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

mod cards;
mod chess;

const GRAPHQL_URL: &str = "https://api.github.com/graphql";
const DAY_SECS: i64 = 86_400;

const QUERY: &str = r#"
query($login: String!, $from: DateTime!, $to: DateTime!, $cursor: String) {
  user(login: $login) {
    login
    contributionsCollection(from: $from, to: $to) {
      totalCommitContributions
      contributionCalendar {
        totalContributions
        weeks {
          contributionDays { date contributionCount weekday }
        }
      }
      commitContributionsByRepository(maxRepositories: 100) {
        contributions(first: 1, orderBy: {field: OCCURRED_AT, direction: DESC}) {
          nodes { occurredAt }
        }
      }
    }
    pullRequests(states: MERGED) { totalCount }
    publicRepositories: repositories(ownerAffiliations: OWNER, privacy: PUBLIC) {
      totalCount
    }
    ownedNonFork: repositories(
      first: 100
      after: $cursor
      ownerAffiliations: OWNER
      privacy: PUBLIC
      isFork: false
      orderBy: {field: PUSHED_AT, direction: DESC}
    ) {
      pageInfo { hasNextPage endCursor }
      nodes {
        stargazerCount
        languages(first: 20, orderBy: {field: SIZE, direction: DESC}) {
          edges {
            size
            node { name }
          }
        }
      }
    }
  }
}
"#;

#[derive(Debug, Default, Clone)]
pub(crate) struct Language {
    pub(crate) name: String,
    pub(crate) bytes: u64,
}

#[derive(Debug, Default, Clone)]
pub(crate) struct Stats {
    pub(crate) username: String,
    pub(crate) commits_12mo: u64,
    pub(crate) stars: u64,
    pub(crate) public_repos: u64,
    pub(crate) merged_prs: u64,
    pub(crate) languages: Vec<Language>, // top 5, sorted by bytes descending
    pub(crate) total_language_bytes: u64,
    pub(crate) latest_commit_date: Option<String>, // YYYY-MM-DD, UTC
    pub(crate) contributions_total: u64,
    pub(crate) contribution_days: Vec<ContributionDay>,
}

#[derive(Debug, Default, Clone)]
pub(crate) struct ContributionDay {
    pub date: String,
    pub count: u32,
    pub week: usize,
    pub weekday: usize, // 0 = Sunday
}

#[derive(Debug, Deserialize)]
struct GraphQlResponse {
    data: Option<Value>,
    errors: Option<Vec<GraphQlError>>,
}

#[derive(Debug, Deserialize)]
struct GraphQlError {
    message: String,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("profile-card: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let command = env::args().nth(1).unwrap_or_else(|| "stats".to_string());
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| format!("system clock before Unix epoch: {e}"))?
        .as_secs() as i64;
    let today = format_date(now);

    match command.as_str() {
        "chess-board" => return chess::render_current_board(&today),
        "chess-move" => return chess::apply_issue_move(&today),
        "soc" => return cards::write_soc_cards(&today),
        "stats" | "all" | "cards" | "topo" | "city" => {}
        other => return Err(format!("unknown command '{other}'")),
    }

    // Fixture mode for local verification: render topo/city from a JSON
    // contributions file instead of the GraphQL API.
    if let Ok(path) = env::var("CONTRIBUTIONS_JSON") {
        if matches!(command.as_str(), "cards" | "topo" | "city") {
            let stats = cards::stats_from_contributions_json(&path)?;
            return cards::write_contribution_cards(&stats, &today, &command);
        }
    }

    let token = env::var("GITHUB_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty())
        .ok_or("GITHUB_TOKEN is not set")?;
    let username = env::var("GITHUB_USERNAME")
        .ok()
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| "0xsabry".to_string());

    let stats = fetch_stats(&token, &username, now)?;

    if matches!(command.as_str(), "stats" | "all") {
        write_stats_cards(&stats, &today)?;
    }
    if matches!(command.as_str(), "all" | "cards" | "topo" | "city") {
        cards::write_contribution_cards(&stats, &today, &command)?;
    }
    if command == "all" {
        // SOC data is produced by scripts/fetch_soc.py; a missing file
        // must not block the other cards from updating.
        match cards::write_soc_cards(&today) {
            Ok(()) => {}
            Err(err) => eprintln!("profile-card: skipping SOC card: {err}"),
        }
    }
    println!(
        "@{}: {} commits (12 mo), {} stars, {} public repos, {} merged PRs, latest commit {}",
        stats.username,
        stats.commits_12mo,
        stats.stars,
        stats.public_repos,
        stats.merged_prs,
        stats.latest_commit_date.as_deref().unwrap_or("—"),
    );
    Ok(())
}

fn write_stats_cards(stats: &Stats, today: &str) -> Result<(), String> {
    for (file, theme) in [("stats-light.svg", Theme::light()), ("stats-dark.svg", Theme::dark())] {
        write_svg(file, &render_svg(stats, &theme, today))?;
    }
    Ok(())
}

pub(crate) fn write_svg(file: &str, svg: &str) -> Result<(), String> {
    let dir = assets_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let path = dir.join(file);
    fs::write(&path, svg).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    println!("wrote {}", path.display());
    Ok(())
}

/// Repository root relative to the current directory (the generator is
/// run from `profile-card/` in CI, from the repo root locally).
pub(crate) fn repo_root() -> PathBuf {
    if PathBuf::from("../README.md").is_file() {
        PathBuf::from("..")
    } else {
        PathBuf::from(".")
    }
}

pub(crate) fn assets_dir() -> PathBuf {
    if let Ok(dir) = env::var("ASSETS_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    // Run from profile-card/ (CI): the repository assets/ sits one level up.
    if PathBuf::from("../assets").is_dir() || PathBuf::from("../README.md").is_file() {
        return PathBuf::from("../assets");
    }
    PathBuf::from("assets")
}

fn fetch_stats(token: &str, username: &str, now: i64) -> Result<Stats, String> {
    let from = format_datetime(now - 365 * DAY_SECS);
    let to = format_datetime(now);

    let mut stats = Stats {
        username: username.to_string(),
        ..Stats::default()
    };
    let mut languages: BTreeMap<String, Language> = BTreeMap::new();
    let mut cursor: Option<String> = None;

    loop {
        let body = json!({
            "query": QUERY,
            "variables": {
                "login": username,
                "from": from,
                "to": to,
                "cursor": cursor,
            }
        });

        let response = ureq::post(GRAPHQL_URL)
            .set("Authorization", &format!("Bearer {token}"))
            .set("Accept", "application/vnd.github+json")
            .set("User-Agent", "0xsabry-profile-card")
            .send_json(body);

        let parsed: GraphQlResponse = match response {
            Ok(resp) => resp
                .into_json()
                .map_err(|e| format!("cannot parse GitHub response: {e}"))?,
            Err(ureq::Error::Status(code, resp)) => {
                let detail = resp.into_string().unwrap_or_default();
                let detail: String = detail.chars().take(300).collect();
                return Err(format!("GitHub GraphQL HTTP {code}: {detail}"));
            }
            Err(e) => return Err(format!("GitHub GraphQL request failed: {e}")),
        };

        if let Some(errors) = parsed.errors.filter(|e| !e.is_empty()) {
            let messages: Vec<&str> = errors.iter().map(|e| e.message.as_str()).collect();
            return Err(format!("GitHub GraphQL error: {}", messages.join("; ")));
        }
        let data = parsed.data.ok_or("GitHub GraphQL response had no data")?;
        let user = data
            .get("user")
            .filter(|u| !u.is_null())
            .ok_or_else(|| format!("GitHub user '{username}' not found"))?;

        stats.username = get_str(user, "login").unwrap_or(username).to_string();
        let contributions = &user["contributionsCollection"];
        stats.commits_12mo = get_u64(contributions, "totalCommitContributions");
        stats.latest_commit_date = latest_commit_date(contributions);
        let calendar = &contributions["contributionCalendar"];
        stats.contributions_total = get_u64(calendar, "totalContributions");
        stats.contribution_days = parse_contribution_days(calendar);
        stats.merged_prs = get_u64(&user["pullRequests"], "totalCount");
        stats.public_repos = get_u64(&user["publicRepositories"], "totalCount");

        let repos = &user["ownedNonFork"];
        if let Some(nodes) = repos["nodes"].as_array() {
            for repo in nodes {
                stats.stars += get_u64(repo, "stargazerCount");
                if let Some(edges) = repo["languages"]["edges"].as_array() {
                    for edge in edges {
                        let size = get_u64(edge, "size");
                        let Some(name) = get_str(&edge["node"], "name") else {
                            continue;
                        };
                        if size == 0 {
                            continue;
                        }
                        let entry = languages.entry(name.to_string()).or_insert_with(|| Language {
                            name: name.to_string(),
                            bytes: 0,
                        });
                        entry.bytes += size;
                    }
                }
            }
        }

        let page = &repos["pageInfo"];
        let has_next = page["hasNextPage"].as_bool().unwrap_or(false);
        if !has_next {
            break;
        }
        cursor = get_str(page, "endCursor").map(str::to_string);
        if cursor.is_none() {
            break;
        }
    }

    let mut all: Vec<Language> = languages.into_values().collect();
    stats.total_language_bytes = all.iter().map(|l| l.bytes).sum();
    all.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    all.truncate(5);
    stats.languages = all;
    Ok(stats)
}

fn parse_contribution_days(calendar: &Value) -> Vec<ContributionDay> {
    let mut days = Vec::new();
    if let Some(weeks) = calendar["weeks"].as_array() {
        for (week, week_value) in weeks.iter().enumerate() {
            if let Some(entries) = week_value["contributionDays"].as_array() {
                for entry in entries {
                    days.push(ContributionDay {
                        date: get_str(entry, "date").unwrap_or_default().to_string(),
                        count: get_u64(entry, "contributionCount") as u32,
                        week,
                        weekday: get_u64(entry, "weekday") as usize,
                    });
                }
            }
        }
    }
    days
}

fn latest_commit_date(contributions: &Value) -> Option<String> {
    let mut latest: Option<String> = None;
    if let Some(by_repo) = contributions["commitContributionsByRepository"].as_array() {
        for repo in by_repo {
            if let Some(nodes) = repo["contributions"]["nodes"].as_array() {
                for node in nodes {
                    if let Some(occurred) = get_str(node, "occurredAt") {
                        // ISO-8601 UTC, e.g. 2026-12-19T13:49:10Z — the date
                        // prefix is already the UTC calendar date.
                        if occurred.len() >= 10 {
                            let date = &occurred[..10];
                            if latest.as_deref().map_or(true, |l| date > l) {
                                latest = Some(date.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    latest
}

fn get_u64(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn get_str<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

// ---------- dates (UTC, no chrono dependency) ----------

/// Civil date from days since the Unix epoch (Howard Hinnant's algorithm).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn format_date(epoch_secs: i64) -> String {
    let (y, m, d) = civil_from_days(epoch_secs.div_euclid(DAY_SECS));
    format!("{y:04}-{m:02}-{d:02}")
}

fn format_datetime(epoch_secs: i64) -> String {
    let secs = epoch_secs.rem_euclid(DAY_SECS);
    format!(
        "{}T{:02}:{:02}:{:02}Z",
        format_date(epoch_secs),
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    )
}

// ---------- SVG rendering ----------

pub(crate) struct Theme {
    pub(crate) bg: &'static str,
    pub(crate) border: &'static str,
    pub(crate) ink: &'static str,
    pub(crate) muted: &'static str,
    pub(crate) accent: &'static str,
    pub(crate) track: &'static str,
    /// Restrained editorial palette for language segments, deliberately
    /// not GitHub's language colours (no neon blue/purple, no glow).
    pub(crate) palette: [&'static str; 5],
}

impl Theme {
    pub(crate) fn light() -> Self {
        Theme {
            bg: "#FAFAF9",
            border: "#E5E5E0",
            ink: "#18181B",
            muted: "#64748B",
            accent: "#0F766E",
            track: "#E7E5E0",
            palette: ["#0F766E", "#475569", "#B45309", "#9A3412", "#4D7C0F"],
        }
    }
    pub(crate) fn dark() -> Self {
        Theme {
            bg: "#111315",
            border: "#262A30",
            ink: "#F4F4F5",
            muted: "#94A3B8",
            accent: "#2DD4BF",
            track: "#262A30",
            palette: ["#2DD4BF", "#94A3B8", "#D97706", "#EA580C", "#65A30D"],
        }
    }
}

pub(crate) const FONT: &str = "-apple-system, 'Segoe UI', Inter, Helvetica, Arial, sans-serif";

/// CSS animations embedded in every SVG. GitHub serves README images
/// without JavaScript, but CSS/SMIL animation inside the SVG itself
/// runs. All motion is disabled for prefers-reduced-motion.
pub(crate) fn anim_style() -> &'static str {
    "<style>\
@keyframes rise{from{opacity:0;transform:translateY(9px)}to{opacity:1;transform:translateY(0)}}\
@keyframes growx{from{transform:scaleX(0)}to{transform:scaleX(1)}}\
@keyframes pulse{0%,100%{opacity:1}50%{opacity:.3}}\
@keyframes flow{to{stroke-dashoffset:-20}}\
@keyframes blink{0%,100%{opacity:1}50%{opacity:.15}}\
.rise{animation:rise .7s cubic-bezier(.22,.8,.32,1) both}\
.growx{transform-box:fill-box;transform-origin:left center;animation:growx 1.1s cubic-bezier(.22,.8,.32,1) both}\
.pulse{animation:pulse 2.2s ease-in-out infinite}\
.blink{animation:blink 1.6s ease-in-out infinite}\
.flow{stroke-dasharray:5 5;animation:flow 1.4s linear infinite}\
@media (prefers-reduced-motion:reduce){*{animation:none!important}}\
</style>\n"
}

fn render_svg(stats: &Stats, theme: &Theme, today: &str) -> String {
    let mut s = String::with_capacity(4096);
    let username = escape_xml(&stats.username);

    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" height=\"220\" viewBox=\"0 0 800 220\" role=\"img\" aria-label=\"GitHub activity for {username}\">\n"
    ));
    s.push_str(&format!(
        "  <title>GitHub activity — {username}</title>\n  <rect x=\"0.5\" y=\"0.5\" width=\"799\" height=\"219\" rx=\"12\" fill=\"{}\" stroke=\"{}\"/>\n",
        theme.bg, theme.border
    ));

    s.push_str(anim_style());
    // Header
    s.push_str("  <g class=\"rise\">\n");
    s.push_str(&format!(
        "  <rect x=\"32\" y=\"28\" width=\"28\" height=\"3\" rx=\"1.5\" fill=\"{}\"/>\n",
        theme.accent
    ));
    s.push_str(&text(32.0, 58.0, 19.0, 650, theme.ink, "start", "GitHub activity"));
    s.push_str(&text(
        768.0,
        58.0,
        12.5,
        400,
        theme.muted,
        "end",
        &format!("@{}", stats.username),
    ));
    s.push_str("  </g>\n");

    // Left column: 2x2 metric grid
    let metrics: [(&str, u64, bool); 4] = [
        ("COMMITS · 12 MO", stats.commits_12mo, true),
        ("STARS", stats.stars, false),
        ("PUBLIC REPOS", stats.public_repos, false),
        ("MERGED PRS", stats.merged_prs, false),
    ];
    for (i, (label, value, accent)) in metrics.iter().enumerate() {
        let x = if i % 2 == 0 { 32.0 } else { 196.0 };
        let value_y = if i < 2 { 102.0 } else { 160.0 };
        let color = if *accent { theme.accent } else { theme.ink };
        s.push_str(&format!(
            "  <g class=\"rise\" style=\"animation-delay:{}ms\">\n",
            120 + i * 110
        ));
        s.push_str(&text(x, value_y, 27.0, 650, color, "start", &format_number(*value)));
        s.push_str(&label_text(x, value_y + 20.0, theme.muted, label));
        s.push_str("  </g>\n");
    }

    // Divider between columns
    s.push_str(&format!(
        "  <line x1=\"384\" y1=\"76\" x2=\"384\" y2=\"180\" stroke=\"{}\"/>\n",
        theme.border
    ));

    // Right column: top languages
    s.push_str(&label_text(416.0, 86.0, theme.muted, "TOP LANGUAGES"));
    s.push_str(&render_language_bar(stats, theme));
    s.push_str(&render_language_legend(stats, theme));

    // Footer
    s.push_str(&format!(
        "  <line x1=\"32\" y1=\"192\" x2=\"768\" y2=\"192\" stroke=\"{}\"/>\n",
        theme.border
    ));
    s.push_str(&text(
        32.0,
        209.0,
        11.0,
        400,
        theme.muted,
        "start",
        &format!("Generated in Rust • Last updated {today}"),
    ));
    let latest = stats.latest_commit_date.as_deref().unwrap_or("—");
    s.push_str(&text(
        768.0,
        209.0,
        11.0,
        400,
        theme.muted,
        "end",
        &format!("Latest commit {latest}"),
    ));

    s.push_str("</svg>\n");
    s
}

fn render_language_bar(stats: &Stats, theme: &Theme) -> String {
    let (x, y, w, h) = (416.0_f64, 98.0_f64, 352.0_f64, 10.0_f64);
    let mut s = format!(
        "  <clipPath id=\"bar\"><rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" rx=\"5\"/></clipPath>\n"
    );
    s.push_str(&format!(
        "  <g clip-path=\"url(#bar)\">\n    <rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" fill=\"{}\"/>\n  </g>\n  <g clip-path=\"url(#bar)\" class=\"growx\" style=\"animation-delay:350ms\">\n",
        theme.track
    ));
    let mut cursor = x;
    for (i, lang) in stats.languages.iter().enumerate() {
        let pct = percentage(lang.bytes, stats.total_language_bytes);
        let mut seg_w = w * pct / 100.0;
        if seg_w > 0.0 && seg_w < 1.5 {
            seg_w = 1.5; // keep a visible sliver for tiny shares
        }
        if cursor + seg_w > x + w {
            seg_w = (x + w - cursor).max(0.0);
        }
        if seg_w > 0.0 {
            s.push_str(&format!(
                "    <rect x=\"{cursor:.2}\" y=\"{y}\" width=\"{seg_w:.2}\" height=\"{h}\" fill=\"{}\"/>\n",
                language_color(theme, i)
            ));
            cursor += seg_w;
        }
    }
    s.push_str("  </g>\n");
    s
}

fn render_language_legend(stats: &Stats, theme: &Theme) -> String {
    if stats.languages.is_empty() {
        return text(416.0, 134.0, 12.5, 400, theme.muted, "start", "No language data yet");
    }
    let mut s = String::new();
    for (i, lang) in stats.languages.iter().enumerate() {
        let col_x = if i % 2 == 0 { 416.0 } else { 600.0 };
        let row_y = 134.0 + (i / 2) as f64 * 24.0;
        let pct = percentage(lang.bytes, stats.total_language_bytes);
        s.push_str(&format!(
            "  <g class=\"rise\" style=\"animation-delay:{}ms\">\n",
            500 + i * 90
        ));
        s.push_str(&format!(
            "  <circle cx=\"{:.0}\" cy=\"{:.0}\" r=\"4\" fill=\"{}\"/>\n",
            col_x + 4.0,
            row_y - 4.0,
            language_color(theme, i)
        ));
        s.push_str(&text(
            col_x + 16.0,
            row_y,
            12.5,
            500,
            theme.ink,
            "start",
            &truncate(&lang.name, 17),
        ));
        s.push_str(&text(
            col_x + 168.0,
            row_y,
            12.5,
            400,
            theme.muted,
            "end",
            &format_percentage(pct),
        ));
        s.push_str("  </g>\n");
    }
    s
}

fn language_color(theme: &Theme, index: usize) -> &'static str {
    theme.palette[index % theme.palette.len()]
}

fn percentage(bytes: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        bytes as f64 * 100.0 / total as f64
    }
}

fn format_percentage(pct: f64) -> String {
    if pct > 0.0 && pct < 0.05 {
        "<0.1%".to_string()
    } else {
        format!("{pct:.1}%")
    }
}

pub(crate) fn format_number(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub(crate) fn truncate(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        let kept: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{kept}…")
    }
}

pub(crate) fn text(x: f64, y: f64, size: f64, weight: u32, fill: &str, anchor: &str, content: &str) -> String {
    format!(
        "  <text x=\"{x:.0}\" y=\"{y:.0}\" font-family=\"{FONT}\" font-size=\"{size}\" font-weight=\"{weight}\" fill=\"{fill}\" text-anchor=\"{anchor}\">{}</text>\n",
        escape_xml(content)
    )
}

pub(crate) fn label_text(x: f64, y: f64, fill: &str, content: &str) -> String {
    format!(
        "  <text x=\"{x:.0}\" y=\"{y:.0}\" font-family=\"{FONT}\" font-size=\"10.5\" font-weight=\"600\" letter-spacing=\"1.2\" fill=\"{fill}\">{}</text>\n",
        escape_xml(content)
    )
}

pub(crate) fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_stats() -> Stats {
        Stats {
            username: "0xsabry".to_string(),
            commits_12mo: 1234,
            stars: 56,
            public_repos: 21,
            merged_prs: 49,
            languages: vec![
                Language { name: "Python".into(), bytes: 600 },
                Language { name: "Rust".into(), bytes: 250 },
                Language { name: "Shell".into(), bytes: 100 },
                Language { name: "A&B <Lang>".into(), bytes: 40 },
                Language { name: "Jupyter Notebook".into(), bytes: 10 },
            ],
            total_language_bytes: 1000,
            latest_commit_date: Some("2026-12-19".into()),
            ..Stats::default()
        }
    }

    #[test]
    fn escapes_xml_entities() {
        assert_eq!(escape_xml("a & b <c> \"d\" 'e'"), "a &amp; b &lt;c&gt; &quot;d&quot; &apos;e&apos;");
    }

    #[test]
    fn svg_is_well_formed_shape_and_escaped() {
        for theme in [Theme::light(), Theme::dark()] {
            let svg = render_svg(&sample_stats(), &theme, "2026-12-28");
            assert!(svg.contains("viewBox=\"0 0 800 220\""));
            assert!(svg.contains("Generated in Rust • Last updated 2026-12-28"));
            assert!(svg.contains("Latest commit 2026-12-19"));
            assert!(svg.contains("1,234"));
            assert!(svg.contains("A&amp;B &lt;Lang&gt;"));
            assert!(!svg.contains("A&B <Lang>"));
            assert!(svg.contains("60.0%"));
            assert!(svg.contains("25.0%"));
            assert!(svg.trim_end().ends_with("</svg>"));
        }
    }

    #[test]
    fn empty_languages_do_not_break_rendering() {
        let stats = Stats::default();
        let svg = render_svg(&stats, &Theme::light(), "2026-12-28");
        assert!(svg.contains("No language data yet"));
        assert!(svg.contains("Latest commit —"));
    }

    #[test]
    fn dates_are_utc_correct() {
        assert_eq!(format_datetime(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_date(1_798_000_000), "2026-12-23");
        assert_eq!(format_datetime(1_798_000_000), "2026-12-23T04:26:40Z");
    }

    #[test]
    fn percentages_and_numbers() {
        assert_eq!(percentage(1, 4), 25.0);
        assert_eq!(percentage(5, 0), 0.0);
        assert_eq!(format_percentage(0.01), "<0.1%");
        assert_eq!(format_number(0), "0");
        assert_eq!(format_number(999), "999");
        assert_eq!(format_number(1_234_567), "1,234,567");
    }
}
