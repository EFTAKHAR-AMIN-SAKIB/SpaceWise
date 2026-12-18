use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::models::GitState;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const GIT_TIMEOUT: Duration = Duration::from_secs(3);

fn run_git(root: &Path, args: &[&str]) -> Option<(bool, String)> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .ok()?;

    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let output = child.wait_with_output().ok()?;
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                return Some((status.success(), stdout));
            }
            Ok(None) => {
                if start.elapsed() >= GIT_TIMEOUT {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => return None,
        }
    }
}

pub fn inspect_git_state(root: &Path) -> GitState {
    if !root.join(".git").exists() {
        return GitState::NotGit;
    }

    let Some((in_tree, tree_out)) = run_git(root, &["rev-parse", "--is-inside-work-tree"]) else {
        return GitState::Unknown;
    };
    // `.git` exists, so any failure from here on means "we can't tell" — never NotGit/Synced.
    if !in_tree || tree_out.trim() != "true" {
        return GitState::Unknown;
    }

    let Some((status_ok, status_out)) = run_git(root, &["status", "--porcelain"]) else {
        return GitState::Unknown;
    };
    if !status_ok {
        return GitState::Unknown;
    }
    if !status_out.trim().is_empty() {
        return GitState::Uncommitted;
    }

    let Some((remote_ok, remote_out)) = run_git(root, &["remote"]) else {
        return GitState::Unknown;
    };
    if !remote_ok {
        return GitState::Unknown;
    }
    if remote_out.trim().is_empty() {
        return GitState::NoRemote;
    }

    match run_git(root, &["rev-list", "--count", "@{u}..HEAD"]) {
        Some((true, count_out)) => match count_out.trim().parse::<u64>() {
            Ok(0) => GitState::Synced,
            Ok(_) => GitState::Unpushed,
            Err(_) => GitState::Unknown,
        },
        Some((false, _)) => GitState::Unpushed,
        None => GitState::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sandbox::default_sandbox_root;
    use std::fs;

    #[test]
    fn test_git_inspection_states() {
        let base = default_sandbox_root().join("phase6-git-test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("create test dir");

        assert_eq!(inspect_git_state(&base), GitState::NotGit);

        // A broken/bogus `.git` must report Unknown, never NotGit or Synced.
        let bogus = default_sandbox_root().join("phase6-git-bogus-test");
        let _ = fs::remove_dir_all(&bogus);
        fs::create_dir_all(bogus.join(".git")).expect("create bogus .git");
        assert_eq!(inspect_git_state(&bogus), GitState::Unknown);
        let _ = fs::remove_dir_all(&bogus);

        let init = run_git(&base, &["init", "-q"]);
        if init.is_none() {
            // git CLI unavailable in environment — skip gracefully
            let _ = fs::remove_dir_all(&base);
            return;
        }

        fs::write(base.join("README.md"), "hello").expect("write readme");
        assert_eq!(inspect_git_state(&base), GitState::Uncommitted);

        let _ = run_git(&base, &["add", "README.md"]);
        let _ = run_git(
            &base,
            &[
                "-c",
                "user.name=SpaceWiseTest",
                "-c",
                "user.email=test@spacewise.local",
                "commit",
                "-q",
                "-m",
                "init",
            ],
        );
        assert_eq!(inspect_git_state(&base), GitState::NoRemote);

        let _ = run_git(&base, &["remote", "add", "origin", "https://example.invalid/repo.git"]);
        assert_eq!(inspect_git_state(&base), GitState::Unpushed);

        let _ = fs::remove_dir_all(&base);
    }
}
