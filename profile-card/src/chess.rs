//! Issue-driven profile chess: visitors play White by opening an issue
//! titled `chess: e2e4` (UCI notation); this Rust engine replies as
//! Black, updates `chess/state.json`, and re-renders the board SVGs.
//! Move legality, SAN, and outcomes come from shakmaty.

use crate::{anim_style, escape_xml, label_text, repo_root, text, write_svg, Theme, FONT};
use serde::{Deserialize, Serialize};
use shakmaty::fen::Fen;
use shakmaty::san::SanPlus;
use shakmaty::uci::UciMove;
use shakmaty::{CastlingMode, Chess, Color, EnPassantMode, KnownOutcome, Move, Outcome, Position, Role, Square};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct GameState {
    pub fen: String,
    pub history_san: Vec<String>,
    pub history_uci: Vec<String>,
    pub status: String,
}

impl Default for GameState {
    fn default() -> Self {
        GameState {
            fen: Fen::from_position(&Chess::default(), EnPassantMode::Legal).to_string(),
            history_san: Vec::new(),
            history_uci: Vec::new(),
            status: "White to move — open an issue titled chess: e2e4".to_string(),
        }
    }
}

fn state_path() -> PathBuf {
    repo_root().join("chess/state.json")
}

fn result_path() -> PathBuf {
    repo_root().join("chess/result.txt")
}

fn load_state() -> GameState {
    fs::read_to_string(state_path())
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_state(state: &GameState) -> Result<(), String> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    let raw = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(&path, raw + "\n").map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn position(state: &GameState) -> Result<Chess, String> {
    let fen = Fen::from_str(&state.fen).map_err(|e| format!("bad FEN in state: {e}"))?;
    fen.into_position(CastlingMode::Standard)
        .map_err(|e| format!("illegal position in state: {e}"))
}

fn write_boards(state: &GameState, today: &str) -> Result<(), String> {
    write_svg("chess-light.svg", &render_board(state, &Theme::light(), today))?;
    write_svg("chess-dark.svg", &render_board(state, &Theme::dark(), today))?;
    Ok(())
}

pub(crate) fn render_current_board(today: &str) -> Result<(), String> {
    let state = load_state();
    save_state(&state)?;
    write_boards(&state, today)
}

/// Entry point for the chess workflow. Reads ISSUE_TITLE / ISSUE_AUTHOR /
/// REPO_OWNER from the environment and writes chess/result.txt with the
/// comment to post, but only for issues that address the chess game.
pub(crate) fn apply_issue_move(today: &str) -> Result<(), String> {
    let title = env::var("ISSUE_TITLE").unwrap_or_default();
    let author = env::var("ISSUE_AUTHOR").unwrap_or_default();
    let owner = env::var("REPO_OWNER").unwrap_or_else(|_| "0xsabry".to_string());

    let Some(rest) = title.trim().to_lowercase().strip_prefix("chess:").map(str::to_string) else {
        println!("not a chess issue; ignoring");
        return Ok(());
    };
    let rest = rest.trim().to_string();

    let mut state = load_state();
    let comment = if rest == "reset" {
        if author == owner {
            state = GameState::default();
            save_state(&state)?;
            write_boards(&state, today)?;
            "♟️ The board has been reset by the owner. White to move — open an issue titled `chess: e2e4` to play.".to_string()
        } else {
            "♟️ Only the repository owner can reset the game.".to_string()
        }
    } else if is_uci(&rest) {
        match apply_visitor_move(&mut state, &rest) {
            Ok(comment) => {
                save_state(&state)?;
                write_boards(&state, today)?;
                comment
            }
            Err(comment) => comment, // illegal move: state untouched
        }
    } else {
        format!(
            "♟️ I could not parse `{}` as a move. Use UCI notation in the issue title, for example `chess: e2e4` (promotion: `chess: e7e8q`, castling: `chess: e1g1`).",
            escape_markdown(&rest)
        )
    };

    let path = result_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    fs::write(&path, comment).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    println!("chess result written");
    Ok(())
}

fn is_uci(text: &str) -> bool {
    let bytes = text.as_bytes();
    (bytes.len() == 4 || bytes.len() == 5)
        && (b'a'..=b'h').contains(&bytes[0])
        && (b'1'..=b'8').contains(&bytes[1])
        && (b'a'..=b'h').contains(&bytes[2])
        && (b'1'..=b'8').contains(&bytes[3])
        && (bytes.len() == 4 || matches!(bytes[4], b'q' | b'r' | b'b' | b'n'))
}

fn escape_markdown(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(c, '`' | '<' | '>' | '\n' | '\r'))
        .take(40)
        .collect()
}

/// Applies a White move and the engine's Black reply. On an illegal move
/// returns Err(comment) and leaves `state` unchanged.
pub(crate) fn apply_visitor_move(state: &mut GameState, uci: &str) -> Result<String, String> {
    let mut pos = position(state).map_err(|e| e)?;
    let mut new_game_note = "";
    if matches!(pos.outcome(), Outcome::Known(_)) {
        *state = GameState::default();
        pos = Chess::default();
        new_game_note = "A new game has started. ";
    }
    if pos.turn() != Color::White {
        return Err("♟️ It is Black's turn; the engine moves automatically after every White move.".to_string());
    }

    let parsed = UciMove::from_str(uci)
        .map_err(|_| format!("♟️ `{uci}` is not valid UCI notation."))?;
    let mv = parsed.to_move(&pos).map_err(|_| {
        let legal: Vec<String> = pos
            .legal_moves()
            .iter()
            .take(14)
            .map(|m| SanPlus::from_move(pos.clone(), *m).to_string())
            .collect();
        format!(
            "♟️ `{uci}` is not a legal move in this position. Some legal moves: {}.",
            legal.join(", ")
        )
    })?;

    let san = SanPlus::from_move(pos.clone(), mv).to_string();
    pos = pos.play(mv).map_err(|e| format!("move failed: {e}"))?;
    state.history_san.push(san.clone());
    state.history_uci.push(uci.to_string());

    let mut comment = format!("♟️ {new_game_note}**{san}** played.");
    match pos.outcome() {
        Outcome::Known(KnownOutcome::Decisive { winner }) => {
            state.status = format!(
                "Checkmate — {} wins. The next chess issue starts a new game.",
                if winner == Color::White { "White (the internet)" } else { "Black (Rust)" }
            );
            comment.push_str(&format!(" Checkmate — {} wins! The next `chess:` issue starts a new game.", if winner == Color::White { "White" } else { "Black" }));
        }
        Outcome::Known(KnownOutcome::Draw) => {
            state.status = "Draw. The next chess issue starts a new game.".to_string();
            comment.push_str(" The game is a draw. The next `chess:` issue starts a new game.");
        }
        Outcome::Unknown => {
            if let Some(reply) = engine_best_move(&pos, 3) {
                let reply_san = SanPlus::from_move(pos.clone(), reply).to_string();
                let reply_uci = UciMove::from_move(reply, CastlingMode::Standard).to_string();
                pos = pos.play(reply).map_err(|e| format!("engine move failed: {e}"))?;
                state.history_san.push(reply_san.clone());
                state.history_uci.push(reply_uci);
                match pos.outcome() {
                    Outcome::Known(KnownOutcome::Decisive { .. }) => {
                        state.status = "Checkmate — Black (Rust) wins. The next chess issue starts a new game.".to_string();
                        comment.push_str(&format!(" The Rust engine replied **{reply_san}** — checkmate, Black wins!"));
                    }
                    Outcome::Known(KnownOutcome::Draw) => {
                        state.status = "Draw. The next chess issue starts a new game.".to_string();
                        comment.push_str(&format!(" The Rust engine replied **{reply_san}**. The game is a draw."));
                    }
                    Outcome::Unknown => {
                        let check = if pos.is_check() { " White is in check." } else { "" };
                        state.status = format!("Black played {reply_san}.{check} White to move.");
                        comment.push_str(&format!(" The Rust engine replied **{reply_san}**.{check} White to move — open another issue titled `chess: <move>` to continue."));
                    }
                }
            }
        }
    }

    state.fen = Fen::from_position(&pos, EnPassantMode::Legal).to_string();
    Ok(comment)
}

// ---------- engine: depth-limited negamax, material + piece-square ----------

fn piece_value(role: Role) -> i32 {
    match role {
        Role::Pawn => 100,
        Role::Knight => 320,
        Role::Bishop => 330,
        Role::Rook => 500,
        Role::Queen => 900,
        Role::King => 20_000,
    }
}

/// Small positional bonus from White's perspective (centralisation and
/// pawn advancement); mirrored for Black.
fn positional(role: Role, square: Square, color: Color) -> i32 {
    let file = square.file() as i32;
    let rank = square.rank() as i32;
    let rank_from_home = if color == Color::White { rank } else { 7 - rank };
    let centre = 7 - ((2 * file - 7).abs() + (2 * rank - 7).abs());
    match role {
        Role::Pawn => rank_from_home * 6 + centre,
        Role::Knight | Role::Bishop => centre * 4,
        Role::Queen => centre,
        Role::Rook => rank_from_home * 2,
        Role::King => -centre * 2,
    }
}

/// Score from the side-to-move's perspective.
fn evaluate(pos: &Chess) -> i32 {
    let board = pos.board();
    let mut score = 0;
    for square in Square::ALL {
        if let Some(piece) = board.piece_at(square) {
            let value = piece_value(piece.role) + positional(piece.role, square, piece.color);
            if piece.color == pos.turn() {
                score += value;
            } else {
                score -= value;
            }
        }
    }
    score
}

fn ordered_moves(pos: &Chess) -> Vec<Move> {
    let mut moves: Vec<Move> = pos.legal_moves().into_iter().collect();
    moves.sort_by_key(|m| {
        let capture = m.capture().map(piece_value).unwrap_or(0);
        let promotion = m.promotion().map(piece_value).unwrap_or(0);
        std::cmp::Reverse(capture * 10 + promotion)
    });
    moves
}

fn search(pos: &Chess, depth: u32, mut alpha: i32, beta: i32, ply: i32) -> i32 {
    match pos.outcome() {
        Outcome::Known(KnownOutcome::Decisive { .. }) => return -100_000 + ply,
        Outcome::Known(KnownOutcome::Draw) => return 0,
        Outcome::Unknown => {}
    }
    if depth == 0 {
        return evaluate(pos);
    }
    let mut best = i32::MIN + 1;
    for mv in ordered_moves(pos) {
        let next = pos.clone().play(mv).expect("legal move");
        let score = -search(&next, depth - 1, -beta, -alpha, ply + 1);
        best = best.max(score);
        alpha = alpha.max(score);
        if alpha >= beta {
            break;
        }
    }
    best
}

pub(crate) fn engine_best_move(pos: &Chess, depth: u32) -> Option<Move> {
    let mut best: Option<Move> = None;
    let mut best_score = i32::MIN + 1;
    let mut alpha = i32::MIN + 1;
    for mv in ordered_moves(pos) {
        let next = pos.clone().play(mv).expect("legal move");
        let score = -search(&next, depth - 1, i32::MIN + 1, -alpha, 1);
        if score > best_score {
            best_score = score;
            best = Some(mv);
        }
        alpha = alpha.max(score);
    }
    best
}

// ---------- board rendering ----------

fn glyph(role: Role, color: Color) -> &'static str {
    match (color, role) {
        (Color::White, Role::King) => "♔",
        (Color::White, Role::Queen) => "♕",
        (Color::White, Role::Rook) => "♖",
        (Color::White, Role::Bishop) => "♗",
        (Color::White, Role::Knight) => "♘",
        (Color::White, Role::Pawn) => "♙",
        (Color::Black, Role::King) => "♚",
        (Color::Black, Role::Queen) => "♛",
        (Color::Black, Role::Rook) => "♜",
        (Color::Black, Role::Bishop) => "♝",
        (Color::Black, Role::Knight) => "♞",
        (Color::Black, Role::Pawn) => "♟",
    }
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            lines.push(line.clone());
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

pub(crate) fn render_board(state: &GameState, theme: &Theme, today: &str) -> String {
    let dark_theme = theme.bg == "#111315";
    let (light_sq, dark_sq) = if dark_theme {
        ("#4B5866", "#2A333C")
    } else {
        ("#EDEBE6", "#8FA8A0")
    };
    let pos = position(state).unwrap_or_default();
    let board = pos.board();

    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"800\" height=\"520\" viewBox=\"0 0 800 520\" role=\"img\" aria-label=\"Profile chess board\">\n  <title>Profile chess — the internet vs Rust</title>\n  <rect x=\"0.5\" y=\"0.5\" width=\"799\" height=\"519\" rx=\"12\" fill=\"{}\" stroke=\"{}\"/>\n",
        theme.bg, theme.border
    );
    s.push_str(anim_style());

    // Board: 8x8 squares of 57px starting at (32, 32).
    let (ox, oy, sq) = (32.0, 32.0, 57.0);
    let last_move = state.history_uci.last().cloned().unwrap_or_default();
    let last_squares: Vec<(usize, usize)> = if last_move.len() >= 4 {
        let b = last_move.as_bytes();
        vec![
            ((b[0] - b'a') as usize, (b[1] - b'1') as usize),
            ((b[2] - b'a') as usize, (b[3] - b'1') as usize),
        ]
    } else {
        Vec::new()
    };
    for rank in 0..8usize {
        for file in 0..8usize {
            let x = ox + file as f64 * sq;
            let y = oy + (7 - rank) as f64 * sq;
            let fill = if (file + rank) % 2 == 1 { light_sq } else { dark_sq };
            s.push_str(&format!(
                "  <rect x=\"{x:.0}\" y=\"{y:.0}\" width=\"{sq:.0}\" height=\"{sq:.0}\" fill=\"{fill}\"/>\n"
            ));
            if last_squares.contains(&(file, rank)) {
                s.push_str(&format!(
                    "  <rect class=\"pulse\" x=\"{x:.0}\" y=\"{y:.0}\" width=\"{sq:.0}\" height=\"{sq:.0}\" fill=\"{}\" fill-opacity=\"0.35\"/>\n",
                    theme.accent
                ));
            }
            if file == 0 {
                s.push_str(&text(x + 4.0, y + 14.0, 10.0, 600, theme.muted, "start", &(rank + 1).to_string()));
            }
            if rank == 0 {
                let label = ((b'a' + file as u8) as char).to_string();
                s.push_str(&text(x + sq - 12.0, y + sq - 5.0, 10.0, 600, theme.muted, "start", &label));
            }
            let square = Square::new((rank * 8 + file) as u32);
            if let Some(piece) = board.piece_at(square) {
                let (fill, stroke) = if piece.color == Color::White {
                    ("#FAFAF9", "#18181B")
                } else if dark_theme {
                    ("#0B0D0F", "#94A3B8")
                } else {
                    ("#18181B", "#18181B")
                };
                // The piece that just moved slides in from its origin square.
                let slide = if last_squares.len() == 2 && last_squares[1] == (file, rank) {
                    let dx = (last_squares[0].0 as f64 - file as f64) * sq;
                    let dy = (rank as f64 - last_squares[0].1 as f64) * sq;
                    format!(
                        "<animateTransform attributeName=\"transform\" type=\"translate\" values=\"{dx:.0} {dy:.0};{dx:.0} {dy:.0};0 0\" keyTimes=\"0;0.18;1\" dur=\"1.1s\" fill=\"freeze\"/>"
                    )
                } else {
                    String::new()
                };
                s.push_str(&format!(
                    "  <text x=\"{:.0}\" y=\"{:.0}\" font-family=\"'Segoe UI Symbol', 'Noto Sans Symbols 2', 'DejaVu Sans', sans-serif\" font-size=\"42\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"0.8\" paint-order=\"stroke\" text-anchor=\"middle\">{}{}</text>\n",
                    x + sq / 2.0,
                    y + sq / 2.0 + 15.0,
                    slide,
                    glyph(piece.role, piece.color)
                ));
            }
        }
    }
    s.push_str(&format!(
        "  <rect x=\"{ox:.0}\" y=\"{oy:.0}\" width=\"{:.0}\" height=\"{:.0}\" fill=\"none\" stroke=\"{}\"/>\n",
        sq * 8.0,
        sq * 8.0,
        theme.border
    ));

    // Side panel.
    let px = 524.0;
    s.push_str(&format!(
        "  <rect x=\"{px:.0}\" y=\"28\" width=\"28\" height=\"3\" rx=\"1.5\" fill=\"{}\"/>\n",
        theme.accent
    ));
    s.push_str(&text(px, 56.0, 19.0, 650, theme.ink, "start", "Profile chess"));
    s.push_str(&text(px, 78.0, 12.5, 400, theme.muted, "start", "The internet (White) vs Rust (Black)"));

    let mut y = 112.0;
    for line in wrap(&state.status, 34).iter().take(3) {
        s.push_str(&text(px, y, 13.0, 600, theme.accent, "start", line));
        y += 19.0;
    }

    y += 10.0;
    s.push_str(&label_text(px, y, theme.muted, "RECENT MOVES"));
    y += 22.0;
    let pairs: Vec<String> = state
        .history_san
        .chunks(2)
        .enumerate()
        .map(|(i, pair)| format!("{}. {}", i + 1, pair.join(" ")))
        .collect();
    if pairs.is_empty() {
        s.push_str(&text(px, y, 12.5, 400, theme.muted, "start", "No moves yet — be the first."));
        y += 20.0;
    } else {
        for line in pairs.iter().rev().take(7).collect::<Vec<_>>().into_iter().rev() {
            s.push_str(&format!(
                "  <text x=\"{px:.0}\" y=\"{y:.0}\" font-family=\"ui-monospace, 'SF Mono', Consolas, monospace\" font-size=\"12.5\" fill=\"{}\">{}</text>\n",
                theme.ink,
                escape_xml(line)
            ));
            y += 20.0;
        }
    }

    y = y.max(356.0) + 6.0;
    s.push_str(&label_text(px, y, theme.muted, "HOW TO PLAY"));
    y += 22.0;
    for line in [
        "Open an issue titled",
        "chess: e2e4  (UCI notation)",
        "Promotion: chess: e7e8q",
        "Castling: chess: e1g1",
        "Rust replies as Black.",
    ] {
        s.push_str(&text(px, y, 12.5, 400, theme.muted, "start", line));
        y += 19.0;
    }
    s.push_str(&text(
        px,
        488.0,
        11.0,
        400,
        theme.muted,
        "start",
        &format!("Generated in Rust • {today}"),
    ));
    let _ = FONT;
    s.push_str("</svg>\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visitor_move_gets_engine_reply() {
        let mut state = GameState::default();
        let comment = apply_visitor_move(&mut state, "e2e4").unwrap();
        assert!(comment.contains("e4"));
        assert_eq!(state.history_san.len(), 2);
        assert_eq!(state.history_san[0], "e4");
        assert!(state.status.contains("White to move"));
    }

    #[test]
    fn illegal_move_leaves_state_unchanged() {
        let mut state = GameState::default();
        let before = state.fen.clone();
        let err = apply_visitor_move(&mut state, "e2e5").unwrap_err();
        assert!(err.contains("not a legal move"));
        assert_eq!(state.fen, before);
        assert!(state.history_san.is_empty());
    }

    #[test]
    fn checkmate_ends_game_without_reply() {
        let mut state = GameState {
            fen: "r1bqkbnr/pppp1ppp/2n5/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4".into(),
            ..GameState::default()
        };
        let comment = apply_visitor_move(&mut state, "h5f7").unwrap();
        assert!(comment.contains("Checkmate"));
        assert_eq!(state.history_san.len(), 1);
        // Next move starts a fresh game.
        apply_visitor_move(&mut state, "d2d4").unwrap();
        assert_eq!(state.history_san[0], "d4");
    }

    #[test]
    fn castling_and_promotion_are_legal() {
        let mut state = GameState {
            fen: "r3k2r/pppppppp/8/8/8/8/PPPPPPPP/R3K2R w KQkq - 0 1".into(),
            ..GameState::default()
        };
        apply_visitor_move(&mut state, "e1g1").unwrap();
        assert_eq!(state.history_san[0], "O-O");

        let mut state = GameState {
            fen: "8/P7/8/8/8/8/k6K/8 w - - 0 1".into(),
            ..GameState::default()
        };
        apply_visitor_move(&mut state, "a7a8q").unwrap();
        assert!(state.history_san[0].starts_with("a8=Q"));
    }

    #[test]
    fn board_renders_pieces_and_status() {
        let state = GameState::default();
        for theme in [Theme::light(), Theme::dark()] {
            let svg = render_board(&state, &theme, "2026-12-28");
            assert!(svg.contains("viewBox=\"0 0 800 520\""));
            assert!(svg.contains("♔") && svg.contains("♟"));
            assert!(svg.contains("Profile chess"));
        }
    }

    #[test]
    fn last_move_piece_slides() {
        let mut state = GameState::default();
        apply_visitor_move(&mut state, "e2e4").unwrap();
        let svg = render_board(&state, &Theme::light(), "2026-12-28");
        assert!(svg.contains("animateTransform"));
        assert!(svg.contains("prefers-reduced-motion"));
    }

    #[test]
    fn uci_validation() {
        assert!(is_uci("e2e4"));
        assert!(is_uci("e7e8q"));
        assert!(!is_uci("e2e9"));
        assert!(!is_uci("hello"));
        assert!(!is_uci("e2e4x"));
    }
}
