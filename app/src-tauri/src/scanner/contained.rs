//! "What is inside this folder?" safety checks.
//!
//! Deleting a folder deletes everything in it, so a folder can never be safer than the most
//! sensitive thing it holds. (Locked paths inside a folder are handled by the `HardGuard`.)

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::models::{Item, Project, Safety};
use crate::platform::windows::is_dir_reparse_point;
use crate::rules::classify::Classifier;
use crate::rules::model::RuleTarget;
use crate::scanner::tree::TreeNode;

/// Upper bound for the live re-check, so one enormous folder can't stall the review dialog.
/// (The scan itself already looked at every entry.)
const MAX_LIVE_ENTRIES: usize = 300_000;

/// Marks `idx` and every folder above it as holding something sensitive.
/// Stops at the first folder already marked, so the total cost stays linear.
pub fn mark_with_ancestors(nodes: &[TreeNode], marked: &mut HashSet<usize>, idx: usize) {
    let mut cur = Some(idx);
    while let Some(i) = cur {
        if !marked.insert(i) {
            break;
        }
        cur = nodes[i].parent_id;
    }
}

/// True when a user-excluded folder lies strictly inside `dir_norm` (both normalized).
pub fn holds_excluded_folder(dir_norm: &str, excluded_norm: &[String]) -> bool {
    let prefix = format!(r"{}\", dir_norm.trim_end_matches('\\'));
    excluded_norm
        .iter()
        .any(|ex| ex.len() > prefix.len() && ex.starts_with(&prefix))
}

/// Raises every marked `Review` folder (and each project root with the folders above it) to
/// `NotRecommended`. Safe / Rebuildable folders keep their rule's level: packages inside
/// `node_modules` or `.venv` ship harmless `.pem` files and are restored by a reinstall.
pub fn raise_containers(
    nodes: &mut [TreeNode],
    items: &mut [Item],
    items_by_id: &HashMap<u64, usize>,
    projects: &[Project],
    marked: &mut HashSet<usize>,
) {
    if !projects.is_empty() {
        let roots: HashSet<u64> = projects.iter().map(|p| p.id).collect();
        let root_indices: Vec<usize> = (0..nodes.len())
            .filter(|&i| nodes[i].is_dir && roots.contains(&nodes[i].id))
            .collect();
        for idx in root_indices {
            mark_with_ancestors(nodes, marked, idx);
        }
    }
    for &idx in marked.iter() {
        let node = &mut nodes[idx];
        if !node.is_dir || node.safety != Safety::Review {
            continue;
        }
        node.safety = Safety::NotRecommended;
        if let Some(&item_idx) = items_by_id.get(&node.id) {
            items[item_idx].safety = Safety::NotRecommended;
        }
    }
}

/// Live check right before deleting: the first Not-recommended entry inside `dir`, if any.
/// Rebuildable / Safe folders are not entered and links are never followed.
pub fn find_sensitive_inside(dir: &Path, classifier: &Classifier) -> Option<PathBuf> {
    let mut stack = vec![dir.to_path_buf()];
    let mut seen = 0usize;
    while let Some(current) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&current) else {
            continue;
        };
        for entry in entries.flatten() {
            seen += 1;
            if seen > MAX_LIVE_ENTRIES {
                return None;
            }
            let path = entry.path();
            let is_dir = entry.file_type().is_ok_and(|t| t.is_dir());
            if is_dir && is_dir_reparse_point(&path) {
                continue;
            }
            let clf = classifier.classify_path(&path, is_dir, 0, false, false);
            match clf.safety {
                Safety::NotRecommended | Safety::Locked => return Some(path),
                Safety::Safe | Safety::Rebuildable if clf.target == RuleTarget::SelfTarget => {}
                _ if is_dir => stack.push(path),
                _ => {}
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cleaner::preflight::run_preflight;
    use crate::models::ScanMode;
    use crate::sandbox::default_sandbox_root;
    use crate::scanner::tree::ScanResult;
    use crate::scanner::walker::run_scan_sync_with_exclusions;
    use std::fs;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    fn scan(root: &Path, excluded: &[String]) -> ScanResult {
        run_scan_sync_with_exclusions(
            "contained".into(),
            ScanMode::Full,
            vec![root.to_string_lossy().into()],
            excluded,
            Arc::new(AtomicBool::new(false)),
            |_| {},
        )
        .expect("scan ok")
        .expect("not cancelled")
    }

    fn write(root: &Path, rel: &str) {
        let f = root.join(rel);
        fs::create_dir_all(f.parent().expect("parent")).expect("mkdir");
        fs::write(f, vec![1u8; 2000]).expect("write");
    }

    fn node_of<'a>(s: &'a ScanResult, path: &Path) -> &'a TreeNode {
        let want = path.to_string_lossy().to_lowercase();
        s.nodes
            .iter()
            .find(|n| n.path.to_lowercase() == want)
            .unwrap_or_else(|| panic!("no node for {want}"))
    }

    #[test]
    fn test_parent_folder_is_never_safer_than_its_contents() {
        let root = default_sandbox_root().join("contained-test");
        let _ = fs::remove_dir_all(&root);
        let p = root.join("FakeProfile");
        for f in [
            r"AppData\Roaming\Microsoft\Credentials\cred",
            r"AppData\Roaming\Microsoft\Other\x.dat",
            r"AppData\Local\Google\Chrome\User Data\Default\History",
            r".claude\settings.json",
            r"code\app\.git\config",
            r"code\app\src\a.js",
            r"plain\node\package.json",
            r"plain\node\node_modules\certs\cacert.pem",
            r"plain\node\node_modules\certs\index.js",
            r"holiday\2024\a.txt",
            r"mix\keep\b.txt",
            r"mix\open\c.txt",
        ] {
            write(&p, f);
        }
        let keep = p.join(r"mix\keep").to_string_lossy().to_string();
        let s = scan(&root, &[keep]);

        for (rel, want) in [
            // Holds Windows' saved passwords → Locked, no override possible.
            (r"AppData\Roaming\Microsoft", Safety::Locked),
            (r"AppData\Roaming\Microsoft\Other", Safety::Review),
            (r"AppData\Local\Google\Chrome", Safety::NotRecommended),
            (r"AppData\Local\Google", Safety::NotRecommended),
            (".claude", Safety::NotRecommended),
            (r"code\app", Safety::NotRecommended),
            ("code", Safety::NotRecommended),
            // A project without git is still the user's code.
            (r"plain\node", Safety::NotRecommended),
            // .pem files that belong to packages don't change node_modules.
            (r"plain\node\node_modules", Safety::Rebuildable),
            // Ordinary personal folders stay Review.
            ("holiday", Safety::Review),
            // Deleting this would take the user's excluded folder with it.
            ("mix", Safety::NotRecommended),
            (r"mix\open", Safety::Review),
        ] {
            let n = node_of(&s, &p.join(rel));
            assert_eq!(n.safety, want, "scan level of {rel}");
            let id = n.id;
            let (r, _) = run_preflight(&s, &[id], &[], true).expect("preflight");
            let free = matches!(want, Safety::Review | Safety::Rebuildable);
            assert_eq!(r.ok.len(), usize::from(free), "allowed without DELETE: {rel}");
            let (r, _) = run_preflight(&s, &[id], &[id], true).expect("preflight");
            assert_eq!(
                r.overrides.len(),
                usize::from(want == Safety::NotRecommended),
                "allowed with DELETE: {rel}"
            );
            assert_eq!(r.blocked.len(), usize::from(want == Safety::Locked), "blocked: {rel}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_sensitive_file_added_after_the_scan_is_caught() {
        let root = default_sandbox_root().join("contained-late-test");
        let _ = fs::remove_dir_all(&root);
        let dir = root.join(r"FakeProfile\stuff");
        write(&dir, r"deep\a.txt");
        let s = scan(&root, &[]);
        let id = node_of(&s, &dir).id;
        assert_eq!(run_preflight(&s, &[id], &[], true).expect("pf").0.ok.len(), 1);

        write(&dir, r"deep\.env");
        let (r, _) = run_preflight(&s, &[id], &[], true).expect("pf");
        assert!(r.ok.is_empty());
        assert!(r.blocked[0].reason.contains(".env"), "{}", r.blocked[0].reason);
        let _ = fs::remove_dir_all(&root);
    }

    /// Diagnostic (read-only): how real top-level folders are classified.
    /// `cargo test --lib print_real_folder_levels -- --ignored --nocapture`
    #[test]
    #[ignore = "scans a real folder; diagnostic only"]
    fn print_real_folder_levels() {
        let home = std::env::var("SPACEWISE_DIAG_ROOT").expect("set SPACEWISE_DIAG_ROOT to a folder");
        let t = std::time::Instant::now();
        let s = scan(Path::new(&home), &[]);
        println!("scan: {:?}, {} nodes", t.elapsed(), s.nodes.len());
        let mut nodes: Vec<_> = s.nodes.iter().filter(|n| n.is_dir && n.depth <= 3).collect();
        nodes.sort_by_key(|n| std::cmp::Reverse(n.size_on_disk));
        for n in nodes.iter().take(70) {
            println!("{:?} {} MB {}", n.safety, n.size_on_disk >> 20, n.path);
        }
        let ids: Vec<u64> = nodes.iter().filter(|n| n.safety == Safety::Review).take(20).map(|n| n.id).collect();
        let t = std::time::Instant::now();
        let (r, _) = run_preflight(&s, &ids, &[], false).expect("preflight");
        println!("preflight of {} folders: {:?}", ids.len(), t.elapsed());
        for b in r.blocked {
            println!("  live check raised: {} — {}", b.path, b.reason);
        }
    }

    #[test]
    fn test_holds_excluded_folder() {
        let ex = vec![r"d:\photos\family".to_string()];
        assert!(holds_excluded_folder(r"d:\photos", &ex));
        assert!(holds_excluded_folder(r"d:\", &ex));
        assert!(!holds_excluded_folder(r"d:\photo", &ex));
        assert!(!holds_excluded_folder(r"d:\photos\family", &ex));
    }
}
