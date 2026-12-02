//! Ferris the crab 🦀, Rust's unofficial mascot, drawn as a colored pixel
//! sprite with a different pose for every mood.
//!
//! Each pose is built on a pixel canvas from parts (body, eyes, mouth, claws,
//! accents), then rendered with half-block characters so every terminal cell
//! shows two stacked pixels.

use super::style::{self, paint};
use super::text::{spaces, width, wrap};

/// Sprite size in pixels. Rendered height is `H / 2` terminal rows.
const W: usize = 28;
const H: usize = 14;

/// Pixel legend:
/// `.` transparent · `o` shell · `s` spikes · `d` belly/legs · `r` claws
/// `w` eye white · `k` dark (pupils, mouth) · `p` tongue
/// `a` the mood's accent color · `y` `g` `c` `m` confetti colors
const BODY: [&str; H] = [
    "............................",
    "............................",
    ".........s..s..s..s.........",
    "........oooooooooooo........",
    ".......oooooooooooooo.......",
    "......oooooooooooooooo......",
    "......oooooooooooooooo......",
    ".....oooooooooooooooooo.....",
    ".....oooooooooooooooooo.....",
    "......oooooooooooooooo......",
    ".......dddddddddddddd.......",
    "......d..d..d..d..d..d......",
    ".....d..d..d....d..d..d.....",
    "....d..d............d..d....",
];

// Eyes are 3x3, stamped at (5, 9); the right eye is mirrored.
const EYE_ROW: usize = 5;
const EYE_COL: usize = 9;
const EYE_OPEN: &[&str] = &["...", ".ww", ".wk"];
const EYE_HAPPY: &[&str] = &["...", ".k.", "k.k"];
const EYE_CLOSED: &[&str] = &["...", "...", "kkk"];
const EYE_WIDE: &[&str] = &["www", "wkw", "www"];
const EYE_ANGRY: &[&str] = &["k..", ".k.", "k.."];
const EYE_UP: &[&str] = &["...", ".wk", ".ww"];

// Mouths are 4x2, stamped centered at (8, 12).
const MOUTH_ROW: usize = 8;
const MOUTH_COL: usize = 12;
const MOUTH_FLAT: &[&str] = &["....", ".kk."];
const MOUTH_SMILE: &[&str] = &["k..k", ".kk."];
const MOUTH_CHEER: &[&str] = &["kkkk", ".pp."];
const MOUTH_O: &[&str] = &[".kk.", ".kk."];
const MOUTH_FROWN: &[&str] = &[".kk.", "k..k"];
const MOUTH_SMIRK: &[&str] = &["...k", "kkk."];

/// Claw poses: (top row, left column, left-claw pixels). Mirrored for the right.
type Claw = (usize, usize, &'static [&'static str]);
const CLAW_REST: Claw = (4, 1, &[".rr.", "r..r", "rrrr", ".rr.", "..rr"]);
const CLAW_SHUT: Claw = (4, 1, &[".rr.", "rrrr", "rrrr", ".rr.", "..rr"]);
const CLAW_UP: Claw = (
    0,
    1,
    &[".rr..", "r..r.", "rrrr.", ".rr..", "..r..", "..rr.", "...rr"],
);
const CLAW_SHRUG: Claw = (6, 1, &["r..r.", "rrrr.", ".rrrr"]);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    /// Nothing to do: Ferris naps.
    Sleepy,
    /// A task was just added.
    Happy,
    /// Tasks are pending: Ferris is on the job.
    Working,
    /// One task done, more to go.
    Proud,
    /// Every task is done!
    Celebrate,
    /// A task was deleted: snip snip.
    Snip,
    /// A task was un-done.
    Shrug,
    /// Something went wrong.
    Panic,
}

/// An accent decoration: (row, col, pixels, also mirror it to the right side).
type Accent = (usize, usize, &'static [&'static str], bool);

struct Pose {
    left_eye: &'static [&'static str],
    right_eye: &'static [&'static str],
    mouth: &'static [&'static str],
    left_claw: Claw,
    right_claw: Claw,
    accents: &'static [Accent],
    accent_color: u8,
    quips: &'static [&'static str],
}

impl Mood {
    fn pose(self) -> Pose {
        match self {
            Mood::Sleepy => Pose {
                left_eye: EYE_CLOSED,
                right_eye: EYE_CLOSED,
                mouth: MOUTH_FLAT,
                left_claw: CLAW_SHRUG,
                right_claw: CLAW_SHRUG,
                // little "z" bubbles drifting up
                accents: &[(2, 22, &["a"], false), (0, 24, &["aa", ".a"], false)],
                accent_color: 117,
                quips: &[
                    "Wake me up when there's work to borrow.",
                    "An empty list is a zero-cost abstraction.",
                    "No tasks, no panics. Bliss.",
                ],
            },
            Mood::Happy => Pose {
                left_eye: EYE_HAPPY,
                right_eye: EYE_HAPPY,
                mouth: MOUTH_SMILE,
                left_claw: CLAW_REST,
                right_claw: CLAW_REST,
                accents: &[(0, 3, &[".a.", "aaa", ".a."], true)],
                accent_color: 114,
                quips: &[
                    "Ownership of this task: transferred to you.",
                    "Pushed onto the Vec. Compiles on the first try!",
                    "I'll keep it safe. No dangling pointers here.",
                ],
            },
            Mood::Working => Pose {
                left_eye: EYE_OPEN,
                right_eye: EYE_OPEN,
                mouth: MOUTH_FLAT,
                left_claw: CLAW_REST,
                right_claw: CLAW_REST,
                // a bead of sweat
                accents: &[(1, 22, &[".a", "aa"], false)],
                accent_color: 117,
                quips: &[
                    "One task at a time. Fearless concurrency can wait.",
                    "Fighting the borrow checker? Fight these first.",
                    "cargo build --release your-productivity",
                ],
            },
            Mood::Proud => Pose {
                left_eye: EYE_HAPPY,
                right_eye: EYE_OPEN,
                mouth: MOUTH_SMILE,
                left_claw: CLAW_REST,
                right_claw: CLAW_UP,
                accents: &[(0, 2, &["a.a", ".a.", "a.a"], false)],
                accent_color: 221,
                quips: &[
                    "Dropped and freed. Memory safe!",
                    "That task's lifetime has ended. Well played.",
                    "Clippy found no warnings in your work ethic.",
                ],
            },
            Mood::Celebrate => Pose {
                left_eye: EYE_HAPPY,
                right_eye: EYE_HAPPY,
                mouth: MOUTH_CHEER,
                left_claw: CLAW_UP,
                right_claw: CLAW_UP,
                accents: &[
                    (0, 8, &["y"], false),
                    (1, 11, &["c"], false),
                    (0, 14, &["m"], false),
                    (1, 16, &["g"], false),
                    (0, 19, &["y"], false),
                    (3, 7, &["m"], false),
                    (3, 20, &["c"], false),
                ],
                accent_color: 221,
                quips: &[
                    "All tests passing. Ship it!",
                    "Zero tasks, zero cost. Peak Rust.",
                    "You've earned a crab rave.",
                ],
            },
            Mood::Snip => Pose {
                left_eye: EYE_ANGRY,
                right_eye: EYE_ANGRY,
                mouth: MOUTH_SMIRK,
                left_claw: CLAW_SHUT,
                right_claw: CLAW_SHUT,
                // "snip" spark lines flying off the claws
                accents: &[(1, 0, &["a...", ".a.a", "..a."], true)],
                accent_color: 203,
                quips: &[
                    "Out of scope, out of mind.",
                    "drop(task); Gone, like it never borrowed anything.",
                    "These claws aren't just for show.",
                ],
            },
            Mood::Shrug => Pose {
                left_eye: EYE_UP,
                right_eye: EYE_UP,
                mouth: MOUTH_FROWN,
                left_claw: CLAW_SHRUG,
                right_claw: CLAW_SHRUG,
                // a pixel "?"
                accents: &[(0, 23, &["aaa", "..a", ".a.", "...", ".a."], false)],
                accent_color: 117,
                quips: &[
                    "Back to mutable state, then.",
                    "Happens to the best of us. Even rustc.",
                    "Unwrapped a little too early, huh?",
                ],
            },
            Mood::Panic => Pose {
                left_eye: EYE_WIDE,
                right_eye: EYE_WIDE,
                mouth: MOUTH_O,
                left_claw: CLAW_UP,
                right_claw: CLAW_UP,
                // pixel "!" on both sides
                accents: &[(0, 7, &["a", "a", ".", "a"], true)],
                accent_color: 203,
                quips: &[
                    "thread 'main' panicked! (well, almost)",
                    "Not a segfault at least. Let's try again.",
                    "This one's a Result::Err, not the end of the world.",
                ],
            },
        }
    }
}

/// A pixel grid; `.` is transparent.
struct Canvas([[char; W]; H]);

impl Canvas {
    fn from_rows(rows: &[&str; H]) -> Self {
        let mut px = [['.'; W]; H];
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.chars().take(W).enumerate() {
                px[r][c] = ch;
            }
        }
        Canvas(px)
    }

    /// Draws `pattern` with its top-left at (row, col). `.` leaves pixels alone.
    fn stamp(&mut self, row: usize, col: usize, pattern: &[&str]) {
        for (dr, line) in pattern.iter().enumerate() {
            for (dc, ch) in line.chars().enumerate() {
                let (r, c) = (row + dr, col + dc);
                if ch != '.' && r < H && c < W {
                    self.0[r][c] = ch;
                }
            }
        }
    }

    /// Draws `pattern` mirrored horizontally, as the right-hand twin of a
    /// left-hand stamp at `col`.
    fn stamp_mirrored(&mut self, row: usize, col: usize, pattern: &[&str]) {
        let width = pattern.iter().map(|l| l.len()).max().unwrap_or(0);
        let flipped: Vec<String> = pattern
            .iter()
            .map(|l| format!("{l:.<width$}").chars().rev().collect())
            .collect();
        let flipped: Vec<&str> = flipped.iter().map(String::as_str).collect();
        self.stamp(row, W - col - width, &flipped);
    }
}

impl Pose {
    fn canvas(&self) -> Canvas {
        let mut cv = Canvas::from_rows(&BODY);
        cv.stamp(EYE_ROW, EYE_COL, self.left_eye);
        cv.stamp_mirrored(EYE_ROW, EYE_COL, self.right_eye);
        cv.stamp(MOUTH_ROW, MOUTH_COL, self.mouth);
        let (row, col, claw) = self.left_claw;
        cv.stamp(row, col, claw);
        let (row, col, claw) = self.right_claw;
        cv.stamp_mirrored(row, col, claw);
        for &(row, col, px, mirror) in self.accents {
            cv.stamp(row, col, px);
            if mirror {
                cv.stamp_mirrored(row, col, px);
            }
        }
        cv
    }

    /// Renders the sprite as `H / 2` lines of half-block characters.
    fn render(&self) -> Vec<String> {
        render_canvas(&self.canvas(), self.accent_color)
    }
}

/// 256-color palette index for a pixel, or `None` if transparent.
fn pixel_color(px: char, accent: u8) -> Option<u8> {
    Some(match px {
        'o' => 208, // Rust orange shell
        's' => 214, // golden spikes
        'd' => 166, // darker belly + legs
        'r' => 202, // red-orange claws
        'w' => 231, // eye white
        'k' => 16,  // pupils, mouth
        'p' => 211, // pink tongue
        'a' => accent,
        'y' => 221,
        'g' => 114,
        'c' => 117,
        'm' => 213,
        _ => return None,
    })
}

fn render_canvas(cv: &Canvas, accent: u8) -> Vec<String> {
    let color = style::enabled();
    (0..H)
        .step_by(2)
        .map(|r| {
            (0..W)
                .map(|c| {
                    let (top, bot) = (cv.0[r][c], cv.0[r + 1][c]);
                    if color {
                        cell(pixel_color(top, accent), pixel_color(bot, accent))
                    } else {
                        mono_cell(top, bot)
                    }
                })
                .collect()
        })
        .collect()
}

/// One terminal cell showing two stacked pixels.
fn cell(top: Option<u8>, bot: Option<u8>) -> String {
    match (top, bot) {
        (None, None) => " ".into(),
        (Some(t), None) => format!("\x1b[38;5;{t}m▀\x1b[0m"),
        (None, Some(b)) => format!("\x1b[38;5;{b}m▄\x1b[0m"),
        (Some(t), Some(b)) if t == b => format!("\x1b[38;5;{t}m█\x1b[0m"),
        (Some(t), Some(b)) => format!("\x1b[38;5;{t};48;5;{b}m▀\x1b[0m"),
    }
}

/// Without color, draw a silhouette; eyes and mouth become holes.
fn mono_cell(top: char, bot: char) -> String {
    let solid = |px: char| !matches!(px, '.' | 'w' | 'k' | 'p');
    match (solid(top), solid(bot)) {
        (false, false) => " ",
        (true, false) => "▀",
        (false, true) => "▄",
        (true, true) => "█",
    }
    .into()
}

// --- dancing -------------------------------------------------------------

/// Leg rows for the "other foot" dance step (rows 11..=13 of the sprite).
const LEGS_STEP: [&str; 3] = [
    "......d..d..d..d..d..d......",
    "......d..d..d..d..d..d......",
    ".....d..d..........d..d.....",
];

/// The 4-beat dance loop: (left claw, right claw, sidestep in columns).
const DANCE_MOVES: [(Claw, Claw, usize); 4] = [
    (CLAW_UP, CLAW_UP, 0),
    (CLAW_UP, CLAW_REST, 2),
    (CLAW_REST, CLAW_REST, 4),
    (CLAW_REST, CLAW_UP, 2),
];

const CONFETTI: [char; 4] = ['y', 'g', 'c', 'm'];
const NOTE_COLORS: [u8; 5] = [208, 221, 114, 117, 213];

/// One frame of Ferris's dance, with a caption line underneath.
/// Every frame has the same number of lines so it can be redrawn in place.
pub fn dance_frame(beat: usize) -> Vec<String> {
    let (left_claw, right_claw, shift) = DANCE_MOVES[beat % DANCE_MOVES.len()];
    let blink = beat % 8 == 6;
    let pose = Pose {
        left_eye: if blink { EYE_CLOSED } else { EYE_HAPPY },
        right_eye: if blink { EYE_CLOSED } else { EYE_HAPPY },
        mouth: if beat % 2 == 0 { MOUTH_CHEER } else { MOUTH_SMILE },
        left_claw,
        right_claw,
        accents: &[],
        accent_color: 221,
        quips: &[],
    };

    let mut cv = pose.canvas();
    if beat % 2 == 1 {
        for (i, row) in LEGS_STEP.iter().enumerate() {
            cv.0[11 + i] = Canvas::from_rows(&BODY).0[0];
            cv.stamp(11 + i, 0, &[row]);
        }
    }
    // fresh confetti every beat, only in empty space so it never covers Ferris
    for _ in 0..7 {
        let (r, c) = (rand::random_range(0..4), rand::random_range(0..W));
        if cv.0[r][c] == '.' {
            cv.0[r][c] = CONFETTI[rand::random_range(0..CONFETTI.len())];
        }
    }

    let mut lines: Vec<String> = render_canvas(&cv, pose.accent_color)
        .into_iter()
        .map(|l| format!("  {}{l}", spaces(shift)))
        .collect();

    let note = if beat % 2 == 0 { "♪" } else { "♫" };
    let color = NOTE_COLORS[beat % NOTE_COLORS.len()];
    let caption = format!("{note} hehehehe crab {note}");
    let pad = 2 + 2 + (W - width(&caption)) / 2;
    lines.push(String::new());
    lines.push(format!(
        "{}{}",
        spaces(pad),
        paint(&caption, &format!("1;38;5;{color}"))
    ));
    lines
}

/// Ferris with a speech bubble: a bold headline plus a random quip.
pub fn say(mood: Mood, headline: &str) -> String {
    let pose = mood.pose();
    let quip = pose.quips[rand::random_range(0..pose.quips.len())];

    const BUBBLE_TEXT: usize = 44;
    let mut text: Vec<(String, &str)> = wrap(headline, BUBBLE_TEXT)
        .into_iter()
        .map(|l| (l, style::BOLD))
        .collect();
    text.extend(wrap(quip, BUBBLE_TEXT).into_iter().map(|l| (l, style::QUIP)));
    let inner = text.iter().map(|(l, _)| width(l)).max().unwrap_or(0);

    let edge = |s: &str| paint(s, style::DIM);
    let mut bubble = vec![edge(&format!(" ╭{}╮", "─".repeat(inner + 2)))];
    for (i, (line, codes)) in text.iter().enumerate() {
        let tail = if i == 0 {
            format!("{}{}", paint("◀", style::DIM), edge("┤"))
        } else {
            format!(" {}", edge("│"))
        };
        bubble.push(format!(
            "{tail} {}{} {}",
            paint(line, codes),
            spaces(inner - width(line)),
            edge("│")
        ));
    }
    bubble.push(edge(&format!(" ╰{}╯", "─".repeat(inner + 2))));

    // the bubble's first text row points at Ferris's eyes (sprite row 3)
    let sprite = pose.render();
    let offset = (EYE_ROW + 1) / 2 - 1;
    let rows = sprite.len().max(offset + bubble.len());

    let mut out = String::new();
    for row in 0..rows {
        out.push_str("  ");
        match sprite.get(row) {
            Some(line) => out.push_str(line),
            None => out.push_str(&spaces(W)),
        }
        if let Some(right) = row.checked_sub(offset).and_then(|i| bubble.get(i)) {
            out.push(' ');
            out.push_str(right);
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Mood; 8] = [
        Mood::Sleepy,
        Mood::Happy,
        Mood::Working,
        Mood::Proud,
        Mood::Celebrate,
        Mood::Snip,
        Mood::Shrug,
        Mood::Panic,
    ];

    #[test]
    fn body_rows_are_full_width() {
        for row in BODY {
            assert_eq!(row.len(), W, "{row:?}");
        }
    }

    #[test]
    fn every_pose_renders_and_is_symmetric_where_it_should_be() {
        for mood in ALL {
            let pose = mood.pose();
            assert_eq!(pose.render().len(), H / 2);
            assert!(!pose.quips.is_empty());
        }
        // a pose with matching sides must produce a mirror-image sprite
        let cv = Mood::Happy.pose().canvas();
        for row in cv.0 {
            let fwd: String = row.iter().collect();
            let rev: String = row.iter().rev().collect();
            assert_eq!(fwd, rev);
        }
    }

    #[test]
    fn dance_frames_are_all_the_same_height() {
        let h = dance_frame(0).len();
        for beat in 0..16 {
            assert_eq!(dance_frame(beat).len(), h);
        }
    }

    #[test]
    fn bubble_has_corners() {
        let out = say(Mood::Happy, "a fairly long headline that will need to wrap around");
        assert!(out.contains('╭') && out.contains('╯'));
    }
}
