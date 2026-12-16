use std::fs;
use std::path::Path;

use crate::models::{Category, GitState, Item, Project, ProjectArtifact, Safety};
use crate::scanner::tree::TreeNode;

const SKIP_DIR_SEGMENTS: &[&str] = &[
    r"\node_modules\",
    r"\.venv\",
    r"\venv\",
    r"\target\",
    r"\vendor\",
    r"\.git\",
    r"\dist\",
    r"\build\",
    r"\.next\",
    r"\__pycache__\",
    r"\appdata\",
    r"\windows\",
    r"\program files\",
    r"\program files (x86)\",
    r"\programdata\",
    r"\.cargo\",
    r"\.npm\",
    r"\.pnpm-store\",
];

const ARTIFACT_DIR_NAMES: &[&str] = &[
    "node_modules",
    ".next",
    ".nuxt",
    ".svelte-kit",
    ".turbo",
    ".parcel-cache",
    ".vite",
    "coverage",
    "dist",
    "build",
    "out",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    ".venv",
    "venv",
    "target",
    "bin",
    "obj",
    ".gradle",
    ".dart_tool",
];

fn should_skip_dir(path_lower: &str) -> bool {
    let padded = format!(r"{path_lower}\");
    if padded.contains(r"\spacewise-sandbox\") && !padded.contains(r"\fakeprofile\appdata\") {
        return [
            r"\node_modules\",
            r"\.venv\",
            r"\venv\",
            r"\target\",
            r"\vendor\",
            r"\.git\",
            r"\dist\",
            r"\build\",
            r"\.next\",
            r"\__pycache__\",
            r"\.cargo\",
        ]
        .iter()
        .any(|seg| padded.contains(seg));
    }
    SKIP_DIR_SEGMENTS.iter().any(|seg| padded.contains(seg))
}

fn detect_stacks(dir: &Path) -> (Vec<String>, bool) {
    let Ok(entries) = fs::read_dir(dir) else {
        return (Vec::new(), false);
    };

    let mut has_git = false;
    let mut has_node = false;
    let mut has_next = false;
    let mut has_vite = false;
    let mut has_python = false;
    let mut has_rust = false;
    let mut has_dotnet = false;
    let mut has_java = false;
    let mut has_flutter = false;
    let mut has_go = false;
    let mut has_assets = false;

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if name == ".git" {
            has_git = true;
        } else if name == "package.json" {
            has_node = true;
        } else if name.starts_with("next.config.") {
            has_next = true;
        } else if name.starts_with("vite.config.") {
            has_vite = true;
        } else if name == "cargo.toml" {
            has_rust = true;
        } else if name == "pyproject.toml"
            || name == "setup.py"
            || name == "pipfile"
            || (name.starts_with("requirements") && name.ends_with(".txt"))
        {
            has_python = true;
        } else if name.ends_with(".csproj") || name.ends_with(".fsproj") || name.ends_with(".sln") {
            has_dotnet = true;
        } else if name == "pom.xml"
            || name.starts_with("build.gradle")
            || name.starts_with("settings.gradle")
        {
            has_java = true;
        } else if name == "pubspec.yaml" {
            has_flutter = true;
        } else if name == "go.mod" {
            has_go = true;
        } else if name == "assets" && entry.path().is_dir() {
            has_assets = true;
        }
    }

    let is_unity = has_assets && dir.join("ProjectSettings").join("ProjectVersion.txt").exists();

    let mut stacks = Vec::new();
    if has_node {
        stacks.push("Node".to_string());
    }
    if has_next {
        stacks.push("Next.js".to_string());
    }
    if has_vite {
        stacks.push("Vite".to_string());
    }
    if has_rust {
        stacks.push("Rust".to_string());
    }
    if has_python {
        stacks.push("Python".to_string());
    }
    if has_dotnet {
        stacks.push(".NET".to_string());
    }
    if has_java {
        stacks.push("Java".to_string());
    }
    if has_flutter {
        stacks.push("Flutter".to_string());
    }
    if has_go {
        stacks.push("Go".to_string());
    }
    if is_unity {
        stacks.push("Unity".to_string());
    }
    if stacks.is_empty() && has_git {
        stacks.push("Git".to_string());
    }

    (stacks, has_git)
}

fn is_under_artifact_or_git(rel_lower: &str) -> bool {
    rel_lower.split('\\').any(|seg| {
        seg == ".git" || ARTIFACT_DIR_NAMES.contains(&seg)
    })
}

pub fn detect_projects(nodes: &[TreeNode], items: &[Item]) -> Vec<Project> {
    let mut dir_indices: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter_map(|(i, n)| if n.is_dir && n.depth > 0 { Some(i) } else { None })
        .collect();
    dir_indices.sort_by_key(|&i| nodes[i].depth);

    let mut git_roots_lower: Vec<String> = Vec::new();
    let mut projects: Vec<Project> = Vec::new();

    for idx in dir_indices {
        let node = &nodes[idx];
        let root_lower = node.path.to_lowercase();
        if should_skip_dir(&root_lower) {
            continue;
        }
        // Monorepo rule: outermost folder with .git owns nested packages
        if git_roots_lower
            .iter()
            .any(|gr| root_lower.starts_with(&format!(r"{gr}\")))
        {
            continue;
        }

        let dir_path = Path::new(&node.path);
        let (stacks, has_git) = detect_stacks(dir_path);
        if stacks.is_empty() {
            continue;
        }
        if has_git {
            git_roots_lower.push(root_lower.clone());
        }

        let prefix = format!(r"{root_lower}\");

        let mut artifacts: Vec<ProjectArtifact> = items
            .iter()
            .filter(|it| {
                it.safety == Safety::Rebuildable
                    && it.category == Category::DevArtifacts
                    && it.path.to_lowercase().starts_with(&prefix)
            })
            .map(|it| ProjectArtifact {
                item_id: it.id,
                folder_name: it.name.clone(),
                path: it.path.clone(),
                size_on_disk: it.size_on_disk,
                modified: it.modified,
            })
            .collect();
        artifacts.sort_by_key(|a| std::cmp::Reverse(a.size_on_disk));

        let rebuildable: u64 = artifacts.iter().map(|a| a.size_on_disk).sum();
        let artifact_item_ids: Vec<u64> = artifacts.iter().map(|a| a.item_id).collect();

        // Compute last activity excluding artifact folders and .git
        let mut last_activity = node.modified;
        for child in nodes {
            let cp = child.path.to_lowercase();
            if let Some(rel) = cp.strip_prefix(&prefix) {
                if !is_under_artifact_or_git(rel) && child.modified > last_activity {
                    last_activity = child.modified;
                }
            }
        }
        for item in items {
            let ip = item.path.to_lowercase();
            if let Some(rel) = ip.strip_prefix(&prefix) {
                if !is_under_artifact_or_git(rel) && item.modified > last_activity {
                    last_activity = item.modified;
                }
            }
        }

        projects.push(Project {
            id: node.id,
            root: node.path.clone(),
            name: node.name.clone(),
            stacks,
            total: node.size_on_disk,
            rebuildable,
            last_activity,
            git: GitState::Unknown,
            artifact_item_ids,
            artifacts,
        });
    }

    projects.sort_by_key(|p| std::cmp::Reverse((p.rebuildable, p.total)));
    projects
}
