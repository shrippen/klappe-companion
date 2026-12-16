//! `companion-demo <world.json> <de|en> <data folder>`: writes the demo world's data sheet into
//! the data folder (see the library). `DEMO_TODAY` (`YYYY-MM-DD`) fixes today, `DEMO_UTC_OFFSET`
//! (seconds east of UTC) the device's offset; the outbox is `outbox` beside the data folder.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use companion_demo::{DemoClock, DemoError, Folders};

const USAGE: &str = "companion-demo <world.json> <de|en> <data folder>\n";

/// Exit status for a wrong command line (sysexits EX_USAGE).
const EXIT_USAGE: u8 = 64;
const OUTBOX: &str = "outbox";

fn run(world: &Path, lang: &str, data: &Path) -> Result<(), DemoError> {
    let text = std::fs::read_to_string(world).map_err(|source| DemoError::Io {
        path: world.to_path_buf(),
        source,
    })?;
    let outbox = data.with_file_name(OUTBOX);
    let offset = std::env::var("DEMO_UTC_OFFSET")
        .ok()
        .and_then(|secs| secs.parse().ok())
        .unwrap_or(0);
    let today = std::env::var("DEMO_TODAY").ok();
    let folders = Folders {
        data,
        outbox: &outbox,
    };

    companion_demo::write(
        &text,
        lang,
        &folders,
        DemoClock::new(offset),
        today.as_deref(),
    )
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [world, lang, data] = args.as_slice() else {
        eprint!("{USAGE}");
        return ExitCode::from(EXIT_USAGE);
    };

    match run(&PathBuf::from(world), lang, &PathBuf::from(data)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("companion-demo: {e}");
            ExitCode::FAILURE
        }
    }
}
