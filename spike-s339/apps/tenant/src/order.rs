//! Claim 9: where and when each test ran, for the run-order measurement.
//!
//! A test calls `record` with its name. Nothing is written unless `S339_ORDER_LOG` names a file.

use std::io::Write;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();

pub fn record(label: &str) {
    let Ok(path) = std::env::var("S339_ORDER_LOG") else {
        return;
    };

    let executable = std::env::args()
        .next()
        .map(|argument| {
            Path::new(&argument)
                .file_name()
                .map_or_else(|| argument.clone(), |name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_default();
    let thread = format!("{:?}", std::thread::current().id());
    let since = START.get_or_init(Instant::now).elapsed().as_micros();

    let line = format!(
        "{executable} pid={} thread={thread} t_us={since} test={label}\n",
        std::process::id()
    );

    let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let _ = file.write_all(line.as_bytes());
}
