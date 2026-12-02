use std::io::{self, IsTerminal, Write};
use std::thread;
use std::time::Duration;

use crate::todo::Result;
use crate::ui;

const BEAT: Duration = Duration::from_millis(220);
const BEATS: usize = 24; // about 5 seconds

/// hehehe crab: Ferris dances in place, redrawing each frame over the last.
pub fn run(forever: bool) -> Result<()> {
    let mut out = io::stdout().lock();

    // piped or redirected: no animation, just one happy frame
    if !io::stdout().is_terminal() {
        writeln!(out)?;
        for line in ui::dance_frame(0) {
            writeln!(out, "{line}")?;
        }
        writeln!(out, "\n{}\n", ui::watermark())?;
        return Ok(());
    }

    writeln!(out)?;
    let mut drawn = 0;
    let mut beat = 0;
    while forever || beat < BEATS {
        let frame = ui::dance_frame(beat);
        if drawn > 0 {
            // jump back to the top of the previous frame
            write!(out, "\x1b[{drawn}A")?;
        }
        for line in &frame {
            write!(out, "\r\x1b[2K{line}\n")?;
        }
        drawn = frame.len();
        out.flush()?;
        thread::sleep(BEAT);
        beat += 1;
    }
    writeln!(out, "\n{}\n", ui::watermark())?;
    Ok(())
}
