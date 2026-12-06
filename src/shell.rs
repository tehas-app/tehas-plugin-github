//! The crate's one effect module (#3326, part P1): every process run of
//! the adapter sits here, and nowhere else — `tests/shell_guard.rs`
//! walks the rest of `src/` and refuses the words. The decision modules
//! read, decide and frame; this module starts a program, waits for one,
//! stops one and execs one. The component build compiles the core with
//! this module left out, so a process run that hides in a decision
//! module is a build failure there and a guard failure here, never a
//! surprise at the wasm edge.
//!
//! The module holds no HTTP: the one shape an exchange takes is the
//! typed seam of [`crate::transport`], and the host's request gate of
//! #3324 decides it. What remains here is gh and curl until #3339 and
//! #3324 retire them, moved whole so the laws written against their
//! answers keep holding byte for byte.
//!
//! The process types are re-exported from here: a decision module names
//! [`Child`] and the like through this module and never through
//! `std::process`, which is one of the words the guard counts.

use std::ffi::OsString;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

pub(crate) use std::os::unix::process::{CommandExt, ExitStatusExt};
pub(crate) use std::process::{Child, ChildStdout, Command, Output, Stdio};

use crate::curl::unavailable;
use tehas_ports::{Outcome, Passing, Sent, Unread};

/// curl started with `argv`, and `config` written to its standard input
/// when given (`argv` then reads it with `--config -`), in an environment
/// of [`crate::curl::ENV`] alone: the one place any curl of the crate
/// starts. The address check of the caller's arguments runs before this;
/// nothing here looks at an address.
pub(crate) fn start(
    program: &Path,
    argv: &[String],
    config: Option<&str>,
) -> Result<(Child, ChildStdout), Outcome> {
    let mut child = Command::new(program)
        .args(argv)
        .env_clear()
        .envs(crate::curl::ENV)
        .stdin(if config.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| unavailable(Passing::Unreachable))?;
    if let Some(config) = config {
        // Dropped once written, so curl reads to its end.
        let wrote = child
            .stdin
            .take()
            .is_some_and(|mut i| i.write_all(config.as_bytes()).is_ok());
        if !wrote {
            stop(&mut child);
            return Err(Outcome::Unavailable {
                why: Passing::Unreachable,
                sent: Sent::No,
            });
        }
    }
    let Some(out) = child.stdout.take() else {
        stop(&mut child);
        return Err(unavailable(Passing::Unreachable));
    };
    Ok((child, out))
}

/// Stop a curl that overran its time: kill it and wait it off, keeping
/// whatever it leaves.
pub(crate) fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// curl's end, once its output is read: 0 with the output whole is the
/// answer's to read; curl's timeout and size codes are the outcomes they
/// name; anything else is unreachable.
pub(crate) fn finish(child: &mut Child, whole: bool) -> Result<(), Outcome> {
    match child.wait().ok().and_then(|s| s.code()) {
        Some(0) if whole => Ok(()),
        Some(28) => Err(unavailable(Passing::Timeout)),
        Some(63) => Err(Outcome::Unread(Unread::TooLarge)),
        _ => Err(unavailable(Passing::Unreachable)),
    }
}

/// One attempt of gh with `words`, its error stream always kept and its
/// output held (piped) only when `keep` says a second attempt may follow
/// and the first answer must not reach the caller; it goes to the
/// caller's streams untouched otherwise. What the answer means is the
/// shim's, not this module's.
pub(crate) fn run(gh: &OsString, words: &[OsString], keep: bool) -> io::Result<Output> {
    Command::new(gh)
        .args(words)
        .stdin(Stdio::inherit())
        .stdout(if keep {
            Stdio::piped()
        } else {
            Stdio::inherit()
        })
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|child| child.wait_with_output())
}

/// Leave this process for the real gh at `gh` with `words`: the one exec
/// of the crate. It answers only when exec itself failed, with the error.
pub(crate) fn exec(gh: &OsString, words: &[OsString]) -> io::Error {
    Command::new(gh).args(words).exec()
}

/// The `n`th scratch directory of this process under the system's
/// temporary directory: the name holds the process id, so two downloads
/// of one process and two processes never share one.
pub(crate) fn scratch_dir(n: u64) -> PathBuf {
    std::env::temp_dir().join(format!("tehas-github-download-{}-{n}", std::process::id()))
}
