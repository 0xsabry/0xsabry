//! Contribution topography, contribution city, and SOC feed cards.
//! All three share the stats card's calm editorial theme.

use crate::{
    anim_style, escape_xml, format_number, label_text, repo_root, text, write_svg,
    ContributionDay, Stats, Theme,
};
use serde::Deserialize;
use std::env;
use std::fs;

// ---------- shared ----------

fn header(s: &mut String, theme: &Theme, title: &str, right: &str) {
    s.push_str("  <g class=\"rise\">\n");
    s.push_str(&format!(
        "  <rect x=\"32\" y=\"24\" width=\"28\" height=\"3\" rx=\"1.5\" fill=\"{}\"/>\n",
        theme.accent
    ));
    s.push_str(&text(32.0, 52.0, 19.0, 650, theme.ink, "start", title));
    s.push_str(&text(768.0, 52.0, 12.5, 400, theme.muted, "end", right));
    s.push_str("  </g>\n");
}

fn footer(s: &mut String, theme: &Theme, height: f64, left: &str, right: &str) {
    s.push_str("  <g class=\"rise\" style=\"animation-delay:600ms\">\n");
    s.push_str(&format!(
        "  <line x1=\"32\" y1=\"{:.0}\" x2=\"768\" y2=\"{:.0}\" stroke=\"{}\"/>\n",
        height - 28.0,
        height - 28.0,
        theme.border
    ));
    s.push_str(&text(32.0, height - 11.0, 11.0, 400, theme.muted, "start", left));
    s.push_str(&text(768.0, height - 11.0, 11.0, 400, theme.muted, "end", right));
    s.push_str("  </g>\n");
}

fn frame(theme: &Theme, height: u32, label: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" height=\"{height}\" viewBox=\"0 0 800 {height}\" role=\"img\" aria-label=\"{}\">\n  <title>{}</title>\n  <rect x=\"0.5\" y=\"0.5\" width=\"799\" height=\"{}\" rx=\"12\" fill=\"{}\" stroke=\"{}\"/>\n",
        escape_xml(label),
        escape_xml(label),
        height - 1,
        theme.bg,
        theme.border
    ) + anim_style()
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn month_label(date: &str) -> Option<&'static str> {
    let month: usize = date.get(5..7)?.parse().ok()?;
    MONTHS.get(month - 1).copied()
}

/// Weeks (columns) present in the contribution days.
fn week_count(days: &[ContributionDay]) -> usize {
    days.iter().map(|d| d.week + 1).max().unwrap_or(0)
}

/// sqrt-scaled grid [week][weekday]; missing days are zero.
fn grid(days: &[ContributionDay]) -> Vec<[f64; 7]> {
    let mut grid = vec![[0.0; 7]; week_count(days)];
    for day in days {
        if day.weekday < 7 {
            grid[day.week][day.weekday] = (day.count as f64).sqrt();
        }
    }
    grid
}

pub(crate) fn write_contribution_cards(
    stats: &Stats,
    today: &str,
    command: &str,
) -> Result<(), String> {
    if matches!(command, "all" | "cards" | "topo") {
        write_svg("topo-light.svg", &render_topo(stats, &Theme::light(), today))?;
        write_svg("topo-dark.svg", &render_topo(stats, &Theme::dark(), today))?;
    }
    if matches!(command, "all" | "cards" | "city") {
        write_svg("city-light.svg", &render_city(stats, &Theme::light(), today))?;
        write_svg("city-dark.svg", &render_city(stats, &Theme::dark(), today))?;
        write_svg("snake-light.svg", &render_snake(stats, &Theme::light(), today))?;
        write_svg("snake-dark.svg", &render_snake(stats, &Theme::dark(), today))?;
    }
    Ok(())
}

/// Fixture loader for local verification without a token:
/// `{"total": 290, "days": [{"date": "...", "count": 1, "week": 0, "weekday": 0}]}`.
pub(crate) fn stats_from_contributions_json(path: &str) -> Result<Stats, String> {
    #[derive(Deserialize)]
    struct Fixture {
        total: u64,
        days: Vec<Day>,
    }
    #[derive(Deserialize)]
    struct Day {
        date: String,
        count: u32,
        week: usize,
        weekday: usize,
    }
    let raw = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let fixture: Fixture =
        serde_json::from_str(&raw).map_err(|e| format!("cannot parse {path}: {e}"))?;
    Ok(Stats {
        username: env::var("GITHUB_USERNAME").unwrap_or_else(|_| "0xsabry".to_string()),
        contributions_total: fixture.total,
        contribution_days: fixture
            .days
            .into_iter()
            .map(|d| ContributionDay {
                date: d.date,
                count: d.count,
                week: d.week,
                weekday: d.weekday,
            })
            .collect(),
        ..Stats::default()
    })
}

// ---------- topographic map (marching squares) ----------

fn bilinear(grid: &[[f64; 7]], x: f64, y: f64) -> f64 {
    if grid.is_empty() {
        return 0.0;
    }
    let max_x = (grid.len() - 1) as f64;
    let x = x.clamp(0.0, max_x);
    let y = y.clamp(0.0, 6.0);
    let x0 = x.floor() as usize;
    let y0 = y.floor() as usize;
    let x1 = (x0 + 1).min(grid.len() - 1);
    let y1 = (y0 + 1).min(6);
    let fx = x - x0 as f64;
    let fy = y - y0 as f64;
    let top = grid[x0][y0] * (1.0 - fx) + grid[x1][y0] * fx;
    let bottom = grid[x0][y1] * (1.0 - fx) + grid[x1][y1] * fx;
    top * (1.0 - fy) + bottom * fy
}

/// One marching-squares contour level as an SVG path of line segments.
/// Coordinates are in grid space; `map` converts to plot pixels.
fn contour_path(
    grid: &[[f64; 7]],
    level: f64,
    map: &dyn Fn(f64, f64) -> (f64, f64),
) -> String {
    if grid.len() < 2 {
        return String::new();
    }
    let nx = (grid.len() - 1) * 5; // sample cells across
    let ny = 6 * 12; // sample cells down
    let sample = |i: usize, j: usize| -> f64 {
        bilinear(
            grid,
            i as f64 / 5.0,
            j as f64 / 12.0,
        )
    };
    let mut path = String::new();
    for j in 0..ny {
        for i in 0..nx {
            let v = [
                sample(i, j),
                sample(i + 1, j),
                sample(i + 1, j + 1),
                sample(i, j + 1),
            ];
            // Edge crossing points, in order: top, right, bottom, left.
            let corners = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let mut points: Vec<(f64, f64)> = Vec::new();
            for e in 0..4 {
                let (a, b) = (e, (e + 1) % 4);
                if (v[a] >= level) != (v[b] >= level) {
                    let t = (level - v[a]) / (v[b] - v[a]);
                    let gx = (corners[a].0 as f64 + (corners[b].0 as f64 - corners[a].0 as f64) * t) / 5.0;
                    let gy = (corners[a].1 as f64 + (corners[b].1 as f64 - corners[a].1 as f64) * t) / 12.0;
                    points.push(map(gx, gy));
                }
            }
            let pair = |path: &mut String, a: (f64, f64), b: (f64, f64)| {
                path.push_str(&format!("M{:.1} {:.1}L{:.1} {:.1}", a.0, a.1, b.0, b.1));
            };
            match points.len() {
                2 => pair(&mut path, points[0], points[1]),
                4 => {
                    // Saddle: pair by whether the cell centre is inside.
                    let centre = v.iter().sum::<f64>() / 4.0;
                    if centre >= level {
                        pair(&mut path, points[0], points[1]);
                        pair(&mut path, points[2], points[3]);
                    } else {
                        pair(&mut path, points[3], points[0]);
                        pair(&mut path, points[1], points[2]);
                    }
                }
                _ => {}
            }
        }
    }
    path
}

/// 3x3 Gaussian-ish blur over the [week][weekday] grid.
fn smooth(grid: &[[f64; 7]]) -> Vec<[f64; 7]> {
    let kernel = [[1.0, 2.0, 1.0], [2.0, 4.0, 2.0], [1.0, 2.0, 1.0]];
    let mut out = vec![[0.0; 7]; grid.len()];
    for week in 0..grid.len() {
        for weekday in 0..7 {
            let mut sum = 0.0;
            let mut weight = 0.0;
            for dw in -1i32..=1 {
                for dd in -1i32..=1 {
                    let w = week as i32 + dw;
                    let d = weekday as i32 + dd;
                    if w >= 0 && (w as usize) < grid.len() && (0..7).contains(&d) {
                        let k = kernel[(dw + 1) as usize][(dd + 1) as usize];
                        sum += grid[w as usize][d as usize] * k;
                        weight += k;
                    }
                }
            }
            out[week][weekday] = sum / weight;
        }
    }
    out
}

pub(crate) fn render_topo(stats: &Stats, theme: &Theme, today: &str) -> String {
    let days = &stats.contribution_days;
    let grid = grid(days);
    let weeks = grid.len().max(2);
    let (plot_x, plot_y, plot_w, plot_h) = (56.0, 68.0, 712.0, 170.0);
    let map = |gx: f64, gy: f64| {
        (
            plot_x + gx / (weeks - 1) as f64 * plot_w,
            plot_y + gy / 6.0 * plot_h,
        )
    };

    let mut s = frame(theme, 300, "Contribution topography");
    header(
        &mut s,
        theme,
        "Contribution topography",
        &format!("@{} · last 12 months", stats.username),
    );

    // Weekday labels
    for (weekday, label) in [(0, "Sun"), (2, "Tue"), (4, "Thu"), (6, "Sat")] {
        let (_, y) = map(0.0, weekday as f64);
        s.push_str(&text(46.0, y + 3.5, 10.0, 400, theme.muted, "end", label));
    }

    // Smooth the grid twice so isolated busy days become terrain
    // rather than separate islands; the day dots stay exact.
    let smoothed = smooth(&smooth(&grid));
    let max_v = smoothed.iter().flatten().copied().fold(0.0_f64, f64::max);
    if max_v > 0.0 {
        for (i, frac) in [0.08, 0.18, 0.32, 0.48, 0.65, 0.82].iter().enumerate() {
            let path = contour_path(&smoothed, max_v * frac, &map);
            if !path.is_empty() {
                s.push_str(&format!(
                    "  <path class=\"flow\" d=\"{path}\" fill=\"none\" stroke=\"{}\" stroke-opacity=\"{:.2}\" stroke-width=\"{}\"/>\n",
                    theme.accent,
                    0.22 + 0.13 * i as f64,
                    if i >= 4 { 1.4 } else { 1.0 }
                ));
            }
        }
        // Original day points under the contours.
        for day in days.iter().filter(|d| d.count > 0) {
            let (x, y) = map(day.week as f64, day.weekday as f64);
            let r = (1.0 + (day.count as f64).sqrt() * 0.5).min(4.0);
            s.push_str(&format!(
                "  <circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{r:.1}\" fill=\"{}\" fill-opacity=\"0.5\"/>\n",
                theme.accent
            ));
        }
    } else {
        s.push_str(&text(416.0, 160.0, 12.5, 400, theme.muted, "middle", "No contributions yet"));
    }

    // Month labels along the bottom.
    let mut last_label_x = f64::MIN;
    for day in days.iter().filter(|d| d.date.ends_with("-01")) {
        let (x, _) = map(day.week as f64, 0.0);
        if x - last_label_x >= 36.0 {
            if let Some(label) = month_label(&day.date) {
                s.push_str(&text(x, 256.0, 10.0, 400, theme.muted, "middle", label));
                last_label_x = x;
            }
        }
    }

    if let Some(day) = days.iter().max_by_key(|d| d.count).filter(|d| d.count > 0) {
        let (x, y) = map(day.week as f64, day.weekday as f64);
        s.push_str(&format!(
            "  <circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"5\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.5\"><animate attributeName=\"r\" values=\"5;15\" dur=\"2.2s\" repeatCount=\"indefinite\"/><animate attributeName=\"stroke-opacity\" values=\"0.8;0\" dur=\"2.2s\" repeatCount=\"indefinite\"/></circle>\n",
            theme.accent
        ));
    }
    let peak = days.iter().max_by_key(|d| d.count);
    let peak_text = match peak {
        Some(day) if day.count > 0 => format!("Peak {} · {}", day.count, day.date),
        _ => "Peak —".to_string(),
    };
    footer(
        &mut s,
        theme,
        300.0,
        &format!(
            "Generated in Rust • Last updated {today} • {} contributions",
            format_number(stats.contributions_total)
        ),
        &peak_text,
    );
    s.push_str("</svg>\n");
    s
}

// ---------- contribution city (oblique projection) ----------

/// (front, top, side) shades per intensity bucket.
fn city_shades(theme: &Theme, dark: bool, bucket: usize) -> (&'static str, &'static str, &'static str) {
    let _ = theme;
    if dark {
        [
            ("#1E242B", "#262D36", "#171C22"),
            ("#334155", "#475569", "#273449"),
            ("#0F766E", "#14B8A6", "#0B5C56"),
            ("#0D9488", "#2DD4BF", "#0A756B"),
            ("#14B8A6", "#5EEAD4", "#0F766E"),
        ][bucket]
    } else {
        [
            ("#E7E5E0", "#F0EEE9", "#DAD7D0"),
            ("#94A3B8", "#B6C2D2", "#7C8DA6"),
            ("#5B8A7F", "#7FA89C", "#4A7268"),
            ("#0F766E", "#2A9D8F", "#0B5C56"),
            ("#115E59", "#0F766E", "#0B4742"),
        ][bucket]
    }
}

pub(crate) fn render_city(stats: &Stats, theme: &Theme, today: &str) -> String {
    let days = &stats.contribution_days;
    let dark = theme.bg == "#111315";
    let mut s = frame(theme, 300, "Contribution city");
    header(
        &mut s,
        theme,
        "Contribution city",
        &format!("@{} · last 12 months", stats.username),
    );

    // Painter's order: back rows (Saturday) first, front row (Sunday) last.
    let mut ordered: Vec<&ContributionDay> = days.iter().collect();
    ordered.sort_by_key(|d| (std::cmp::Reverse(d.weekday), d.week));
    for day in ordered {
        let bucket = match day.count {
            0 => 0,
            1..=2 => 1,
            3..=5 => 2,
            6..=10 => 3,
            _ => 4,
        };
        let (front, top, side) = city_shades(theme, dark, bucket);
        let x = 64.0 + day.week as f64 * 13.0 - day.weekday as f64 * 2.0;
        let base = 216.0 - day.weekday as f64 * 11.0;
        let (w, dx, dy) = (9.0, 3.5, -3.5);
        let h = if day.count == 0 {
            1.5
        } else {
            4.0 + (day.count as f64).sqrt() * 8.5
        };
        let top_y = base - h;
        s.push_str(&format!(
            "  <g class=\"rise\" style=\"animation-delay:{}ms\">\n",
            day.week * 14 + day.weekday * 40
        ));
        // side face
        s.push_str(&format!(
            "  <polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{side}\"/>\n",
            x + w, top_y, x + w + dx, top_y + dy, x + w + dx, base + dy, x + w, base
        ));
        // front face
        s.push_str(&format!(
            "  <rect x=\"{x:.1}\" y=\"{top_y:.1}\" width=\"{w}\" height=\"{h:.1}\" fill=\"{front}\"/>\n"
        ));
        // top face
        s.push_str(&format!(
            "  <polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{top}\"/>\n",
            x, top_y, x + dx, top_y + dy, x + w + dx, top_y + dy, x + w, top_y
        ));
        s.push_str("  </g>\n");
    }

    let mut last_label_x = f64::MIN;
    for day in days.iter().filter(|d| d.date.ends_with("-01")) {
        let x = 64.0 + day.week as f64 * 13.0;
        if x - last_label_x >= 36.0 {
            if let Some(label) = month_label(&day.date) {
                s.push_str(&text(x, 248.0, 10.0, 400, theme.muted, "middle", label));
                last_label_x = x;
            }
        }
    }

    footer(
        &mut s,
        theme,
        300.0,
        &format!(
            "Generated in Rust • Last updated {today} • {} contributions",
            format_number(stats.contributions_total)
        ),
        "Bar height ∝ √contributions",
    );
    s.push_str("</svg>\n");
    s
}

// ---------- SOC feed (Python fetches, Rust renders) ----------

#[derive(Debug, Deserialize)]
pub(crate) struct SocData {
    pub generated_at: String,
    pub catalog_total: u64,
    pub added_last_7d: u64,
    pub due_next_7d: u64,
    pub ransomware_known: u64,
    pub latest: Vec<SocEntry>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct SocEntry {
    pub cve: String,
    pub vendor: String,
    pub product: String,
    pub added: String,
    pub due: String,
}

pub(crate) fn write_soc_cards(today: &str) -> Result<(), String> {
    let path = env::var("SOC_DATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| repo_root().join("data/soc.json"));
    let raw = fs::read_to_string(&path)
        .map_err(|e| format!("cannot read {}: {e} (run scripts/fetch_soc.py first)", path.display()))?;
    let data: SocData =
        serde_json::from_str(&raw).map_err(|e| format!("cannot parse {}: {e}", path.display()))?;
    write_svg("soc-light.svg", &render_soc(&data, &Theme::light(), today))?;
    write_svg("soc-dark.svg", &render_soc(&data, &Theme::dark(), today))?;
    Ok(())
}

pub(crate) fn render_soc(data: &SocData, theme: &Theme, today: &str) -> String {
    let mut s = frame(theme, 280, "Nightwatch SOC feed");
    header(&mut s, theme, "Nightwatch · SOC feed", "CISA Known Exploited Vulnerabilities");
    s.push_str(&format!(
        "  <circle class=\"blink\" cx=\"262\" cy=\"46\" r=\"4\" fill=\"{}\"/>\n",
        theme.accent
    ));

    let kpis: [(&str, u64, bool); 4] = [
        ("KEV CATALOG", data.catalog_total, true),
        ("ADDED · 7 DAYS", data.added_last_7d, false),
        ("DUE · 7 DAYS", data.due_next_7d, false),
        ("RANSOMWARE-LINKED", data.ransomware_known, false),
    ];
    for (i, (label, value, accent)) in kpis.iter().enumerate() {
        let x = 32.0 + i as f64 * 184.0;
        let color = if *accent { theme.accent } else { theme.ink };
        s.push_str(&format!(
            "  <g class=\"rise\" style=\"animation-delay:{}ms\">\n",
            120 + i * 110
        ));
        s.push_str(&text(x, 96.0, 26.0, 650, color, "start", &format_number(*value)));
        s.push_str(&label_text(x, 116.0, theme.muted, label));
        s.push_str("  </g>\n");
    }

    s.push_str(&format!(
        "  <line x1=\"32\" y1=\"132\" x2=\"768\" y2=\"132\" stroke=\"{}\"/>\n",
        theme.border
    ));
    s.push_str(&label_text(32.0, 150.0, theme.muted, "LATEST ADDITIONS"));
    s.push_str(&label_text(560.0, 150.0, theme.muted, "ADDED"));
    // Right-aligned due header drawn as plain text for alignment.
    s.push_str(&text(768.0, 150.0, 10.5, 600, theme.muted, "end", "DUE"));

    for (i, entry) in data.latest.iter().take(4).enumerate() {
        let y = 174.0 + i as f64 * 23.0;
        s.push_str(&format!(
            "  <g class=\"rise\" style=\"animation-delay:{}ms\">\n",
            450 + i * 130
        ));
        s.push_str(&text(32.0, y, 12.5, 600, theme.accent, "start", &entry.cve));
        let what = crate::truncate(&format!("{} — {}", entry.vendor, entry.product), 44);
        s.push_str(&text(196.0, y, 12.5, 400, theme.ink, "start", &what));
        s.push_str(&text(560.0, y, 12.5, 400, theme.muted, "start", &entry.added));
        s.push_str(&text(768.0, y, 12.5, 400, theme.muted, "end", &entry.due));
        s.push_str("  </g>\n");
    }
    if data.latest.is_empty() {
        s.push_str(&text(32.0, 174.0, 12.5, 400, theme.muted, "start", "No recent KEV additions"));
    }

    footer(
        &mut s,
        theme,
        280.0,
        &format!("Python fetches • Rust renders • Last updated {today}"),
        &format!("Catalog as of {}", data.generated_at),
    );
    s.push_str("</svg>\n");
    s
}


// ---------- contribution snake (SMIL animation) ----------

/// A snake that traverses the contribution calendar in serpentine
/// order, eating every active day, then loops. Pure SMIL: GitHub
/// README images run it without JavaScript.
pub(crate) fn render_snake(stats: &Stats, theme: &Theme, today: &str) -> String {
    let days = &stats.contribution_days;
    let weeks = week_count(days).max(2);
    let dark = theme.bg == "#111315";
    let (x0, y0, step) = (56.0, 84.0, 13.0);
    let centre = |week: usize, weekday: usize| (x0 + week as f64 * step, y0 + weekday as f64 * step);

    // Serpentine visiting order: down even weeks, up odd weeks.
    let mut order: Vec<(usize, usize)> = Vec::new();
    for week in 0..weeks {
        if week % 2 == 0 {
            for weekday in 0..7 {
                order.push((week, weekday));
            }
        } else {
            for weekday in (0..7).rev() {
                order.push((week, weekday));
            }
        }
    }
    let total_cells = order.len().max(1) as f64;
    let arrival = |week: usize, weekday: usize| -> f64 {
        order
            .iter()
            .position(|&cell| cell == (week, weekday))
            .unwrap_or(0) as f64
            / total_cells
    };
    let path: Vec<String> = order
        .iter()
        .map(|&(week, weekday)| {
            let (x, y) = centre(week, weekday);
            format!("{x:.0} {y:.0}")
        })
        .collect();
    let path = format!("M{}", path.join("L"));
    const DUR: f64 = 26.0;

    let mut s = frame(theme, 240, "Contribution snake");
    header(
        &mut s,
        theme,
        "Contribution snake",
        &format!("@{} · last 12 months", stats.username),
    );

    let bucket_fill = |count: u32| -> &str {
        if dark {
            match count {
                0 => "#1E242B",
                1..=2 => "#134E4A",
                3..=5 => "#0F766E",
                6..=10 => "#14B8A6",
                _ => "#2DD4BF",
            }
        } else {
            match count {
                0 => "#E7E5E0",
                1..=2 => "#99C9BE",
                3..=5 => "#5B8A7F",
                6..=10 => "#0F766E",
                _ => "#115E59",
            }
        }
    };

    for day in days {
        let (cx, cy) = centre(day.week, day.weekday);
        if day.count == 0 {
            s.push_str(&format!(
                "  <rect x=\"{:.1}\" y=\"{:.1}\" width=\"9\" height=\"9\" rx=\"2\" fill=\"{}\"/>\n",
                cx - 4.5,
                cy - 4.5,
                bucket_fill(0)
            ));
        } else {
            let f = arrival(day.week, day.weekday);
            let eaten = (f + 0.008).min(0.995);
            s.push_str(&format!(
                "  <rect x=\"{:.1}\" y=\"{:.1}\" width=\"9\" height=\"9\" rx=\"2\" fill=\"{}\"><animate attributeName=\"opacity\" values=\"1;1;0.15;0.15\" keyTimes=\"0;{f:.4};{eaten:.4};1\" dur=\"{DUR}s\" repeatCount=\"indefinite\"/></rect>\n",
                cx - 4.5,
                cy - 4.5,
                bucket_fill(day.count)
            ));
        }
    }

    // Snake body: trailing segments follow the head along the same path.
    let segment_colors: [&str; 6] = if dark {
        ["#2DD4BF", "#14B8A6", "#0D9488", "#0F766E", "#115E59", "#134E4A"]
    } else {
        ["#0F766E", "#12836F", "#2A9D8F", "#5B8A7F", "#7FA89C", "#99C9BE"]
    };
    for (i, color) in segment_colors.iter().enumerate().rev() {
        let r = 5.6 - i as f64 * 0.45;
        s.push_str(&format!(
            "  <circle r=\"{r:.1}\" fill=\"{color}\"><animateMotion dur=\"{DUR}s\" begin=\"-{:.2}s\" repeatCount=\"indefinite\" path=\"{path}\"/></circle>\n",
            i as f64 * 0.16
        ));
    }

    let mut last_label_x = f64::MIN;
    for day in days.iter().filter(|d| d.date.ends_with("-01")) {
        let (x, _) = centre(day.week, 0);
        if x - last_label_x >= 36.0 {
            if let Some(label) = month_label(&day.date) {
                s.push_str(&text(x, 192.0, 10.0, 400, theme.muted, "middle", label));
                last_label_x = x;
            }
        }
    }

    footer(
        &mut s,
        theme,
        240.0,
        &format!(
            "Generated in Rust • Last updated {today} • {} contributions",
            format_number(stats.contributions_total)
        ),
        "The snake eats every active day, then loops",
    );
    s.push_str("</svg>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_stats() -> Stats {
        let mut days = Vec::new();
        for week in 0..53 {
            for weekday in 0..7 {
                days.push(ContributionDay {
                    date: format!("2026-{:02}-{:02}", week / 5 + 1, weekday + 1),
                    count: ((week * 7 + weekday) % 13) as u32,
                    week,
                    weekday,
                });
            }
        }
        Stats {
            username: "0xsabry".into(),
            contributions_total: 290,
            contribution_days: days,
            ..Stats::default()
        }
    }

    #[test]
    fn topo_and_city_render() {
        for theme in [Theme::light(), Theme::dark()] {
            let topo = render_topo(&sample_stats(), &theme, "2026-12-28");
            assert!(topo.contains("viewBox=\"0 0 800 300\""));
            assert!(topo.contains("<path class=\"flow\" d=\"M"));
            assert!(topo.contains("290 contributions"));
            let city = render_city(&sample_stats(), &theme, "2026-12-28");
            assert!(city.contains("viewBox=\"0 0 800 300\""));
            assert!(city.matches("<polygon").count() > 300);
        }
    }

    #[test]
    fn snake_is_animated() {
        for theme in [Theme::light(), Theme::dark()] {
            let svg = render_snake(&sample_stats(), &theme, "2026-12-28");
            assert!(svg.contains("viewBox=\"0 0 800 240\""));
            assert!(svg.contains("animateMotion"));
            assert!(svg.contains("prefers-reduced-motion"));
        }
    }

    #[test]
    fn empty_contributions_do_not_break() {
        let stats = Stats::default();
        assert!(render_topo(&stats, &Theme::light(), "2026-12-28").contains("No contributions yet"));
        assert!(render_city(&stats, &Theme::dark(), "2026-12-28").contains("</svg>"));
    }

    #[test]
    fn soc_renders_and_escapes() {
        let data = SocData {
            generated_at: "2026-12-28".into(),
            catalog_total: 1870,
            added_last_7d: 12,
            due_next_7d: 9,
            ransomware_known: 300,
            latest: vec![SocEntry {
                cve: "CVE-2026-1".into(),
                vendor: "A&B".into(),
                product: "<Widget>".into(),
                added: "2026-12-28".into(),
                due: "2026-12-31".into(),
            }],
        };
        let svg = render_soc(&data, &Theme::light(), "2026-12-28");
        assert!(svg.contains("1,870"));
        assert!(svg.contains("A&amp;B — &lt;Widget&gt;"));
        assert!(svg.contains("viewBox=\"0 0 800 280\""));
    }
}
