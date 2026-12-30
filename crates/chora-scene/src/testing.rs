//! Helpers for the tests of this crate and of the crates above it; behind
//! the `testing` feature outside this crate's own tests.
#![allow(
    clippy::unwrap_used,
    clippy::missing_panics_doc,
    reason = "a test helper: a failure is a failed test"
)]

use std::{
    path::{Path, PathBuf},
    sync::{
        OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};

/// How the folder of a test run starts; the id of its process follows.
const RUN: &str = "chora-tests-";

/// The folder of this test run, for all that its tests write. What a test
/// keeps, or a killed run leaves, goes when a later run starts.
///
/// # Panics
///
/// The folder cannot be made.
#[must_use]
pub fn run_dir() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let all = std::env::temp_dir();
        sweep(&all);
        let own = all.join(format!("{RUN}{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&own);
        std::fs::create_dir_all(&own).unwrap();
        own
    })
}

/// Removes the folders of the test runs whose process has ended.
fn sweep(all: &Path) {
    for entry in std::fs::read_dir(all).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let pid = (name.to_str()).and_then(|n| n.strip_prefix(RUN)?.parse::<u32>().ok());
        if pid.is_some_and(|pid| !Path::new(&format!("/proc/{pid}")).exists()) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// A new, empty folder in [`run_dir`] for one test: named by `name` and a
/// counter of the process, so that two folders of one name never clash.
/// The folder and what is in it go when the value goes, also after a
/// failed test.
///
/// The one copy: the kit re-exports it as `chora_kit::testing::TempDir`.
pub struct TempDir(PathBuf);

impl TempDir {
    /// Makes the folder `name-<n>` in [`run_dir`].
    ///
    /// # Panics
    ///
    /// The folder cannot be made.
    #[must_use]
    pub fn new(name: &str) -> Self {
        let dir = Self::unmade(name);
        std::fs::create_dir_all(&dir.0).unwrap();
        dir
    }

    /// Takes the name of a folder as `new` does but does not make it,
    /// for a test whose code under test makes it. What is there when the
    /// value goes is removed.
    #[must_use]
    pub fn unmade(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        Self(run_dir().join(format!("{name}-{n}")))
    }

    /// Gives up the guard: the folder stays after the test. For a helper
    /// that hands the folder to an object that outlives the helper.
    #[must_use]
    pub fn keep(self) -> PathBuf {
        let path = self.0.clone();
        std::mem::forget(self);
        path
    }

    /// The path of the folder.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl std::ops::Deref for TempDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for TempDir {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<std::ffi::OsStr> for TempDir {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.0.as_os_str()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Whether this is the child that runs one test alone, for a test that
/// changes its whole process. The first call, in the test binary, runs the
/// test `test` again in such a child, which must succeed.
#[must_use]
pub fn alone(test: &str) -> bool {
    const CHILD: &str = "CHORA_TEST_ALONE";
    if std::env::var_os(CHILD).is_some() {
        return true;
    }
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture", "--test-threads=1"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    let words = String::from_utf8_lossy(&child.stderr);
    assert!(child.status.success(), "{words}");
    false
}

#[cfg(test)]
mod tests {
    use super::{RUN, TempDir, sweep};

    /// The folder of a run that has ended goes, that of a live one and
    /// what is not of a test run stay.
    #[test]
    fn a_run_removes_the_folders_of_ended_runs() {
        let all = TempDir::new("chora-temp-sweep");
        let ended = all.path().join(format!("{RUN}{}", u32::MAX));
        let live = all.path().join(format!("{RUN}{}", std::process::id()));
        let other = all.path().join("other");
        for dir in [&ended, &live, &other] {
            std::fs::create_dir(dir).unwrap();
        }
        sweep(all.path());
        assert!(!ended.exists() && live.is_dir() && other.is_dir());
    }

    /// Two folders of one name in one process never clash, and each goes
    /// when its owner goes.
    #[test]
    fn same_name_twice_gives_two_folders_removed_on_drop() {
        let first = TempDir::new("chora-temp-twice");
        let second = TempDir::new("chora-temp-twice");
        assert_ne!(first.path(), second.path());
        assert!(first.path().is_dir() && second.path().is_dir());
        let (a, b) = (first.path().to_path_buf(), second.path().to_path_buf());
        std::fs::write(a.join("file"), b"x").unwrap();
        drop(first);
        assert!(!a.exists(), "the first folder is removed on drop");
        assert!(b.is_dir(), "the second folder stays while it lives");
        drop(second);
        assert!(!b.exists(), "the second folder is removed on drop");
    }
}
