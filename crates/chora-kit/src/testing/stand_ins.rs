//! Programs that stand in for the real ones in a test.

use std::{path::Path, process::Command};

/// Writes the stand-ins `(name, shell code)` as programs into `dir`.
///
/// A child process writes them. While this process has a file open for
/// writing, a test beside this one may start a program: its child holds
/// the file until it runs its own program, and until then a start of the
/// stand-in fails with "text file busy".
///
/// # Panics
///
/// A stand-in cannot be written.
pub fn stand_ins(dir: &Path, fakes: &[(&str, &str)]) {
    for (name, code) in fakes {
        let written = Command::new("sh")
            .args(["-c", r#"printf '%s' "$2" >"$1" && chmod 755 "$1""#, "sh"])
            .arg(dir.join(name))
            .arg(format!("#!/bin/sh\n{code}\n"))
            .status();
        assert!(written.is_ok_and(|status| status.success()), "{name}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Written by this process, about 1 of 50 did not start.
    #[test]
    fn a_stand_in_starts_beside_tests_that_start_programs() {
        let start = |program: &str| Command::new(program).status();
        let dir = crate::testing::TempDir::new("stand-ins");
        let done = AtomicBool::new(false);
        let others = || {
            while !done.load(Ordering::Relaxed) {
                let _ = start("true");
            }
        };
        let failed = std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(others);
            }
            let failed: Vec<_> = (0..300)
                .map(|at| format!("fake-{at}"))
                .filter_map(|name| {
                    stand_ins(dir.path(), &[(&name, "exit 0")]);
                    start(&dir.join(&name).to_string_lossy()).err()
                })
                .collect();
            done.store(true, Ordering::Relaxed);
            failed
        });
        assert!(failed.is_empty(), "{failed:?}");
    }
}
