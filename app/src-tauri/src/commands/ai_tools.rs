use std::collections::HashSet;

use tauri::State;

use crate::error::AppError;
use crate::models::{AiToolBucket, AiToolSummary, Safety};
use crate::platform::windows::{find_running_app, get_running_process_names};
use crate::scanner::tree::ScanResult;
use crate::state::AppState;

struct AiToolSpec {
    id: &'static str,
    name: &'static str,
    initial: &'static str,
    accent_color: &'static str,
    processes: &'static [&'static str],
    command_tip: Option<&'static str>,
    path_markers: &'static [&'static str],
}

const AI_TOOL_SPECS: &[AiToolSpec] = &[
    AiToolSpec {
        id: "antigravity",
        name: "Antigravity",
        initial: "A",
        accent_color: "#3B82F6",
        processes: &["Antigravity.exe", "Antigravity"],
        command_tip: None,
        path_markers: &[
            r"\.gemini\antigravity",
            r"\appdata\roaming\antigravity",
            r"\appdata\roaming\antigravity ide",
            r"\.antigravity\",
        ],
    },
    AiToolSpec {
        id: "claude-code",
        name: "Claude Code",
        initial: "C",
        accent_color: "#2DD4BF",
        processes: &["claude.exe"],
        command_tip: None,
        path_markers: &[r"\.claude\", r"\.claude.json"],
    },
    AiToolSpec {
        id: "claude-desktop",
        name: "Claude Desktop",
        initial: "C",
        accent_color: "#14B8A6",
        processes: &["Claude.exe"],
        command_tip: None,
        path_markers: &[r"\appdata\roaming\claude\"],
    },
    AiToolSpec {
        id: "codex",
        name: "Codex CLI",
        initial: "X",
        accent_color: "#10B981",
        processes: &["codex.exe", "codex"],
        command_tip: None,
        path_markers: &[r"\.codex\"],
    },
    AiToolSpec {
        id: "cursor",
        name: "Cursor",
        initial: "U",
        accent_color: "#6366F1",
        processes: &["Cursor.exe", "Cursor"],
        command_tip: None,
        path_markers: &[r"\.cursor\", r"\appdata\roaming\cursor\"],
    },
    AiToolSpec {
        id: "vscode",
        name: "VS Code",
        initial: "V",
        accent_color: "#A855F7",
        processes: &["Code.exe"],
        command_tip: None,
        path_markers: &[r"\.vscode\", r"\appdata\roaming\code\"],
    },
    AiToolSpec {
        id: "windsurf",
        name: "Windsurf",
        initial: "W",
        accent_color: "#06B6D4",
        processes: &["Windsurf.exe", "Windsurf"],
        command_tip: None,
        path_markers: &[r"\.codeium\", r"\appdata\roaming\windsurf\"],
    },
    AiToolSpec {
        id: "gemini-cli",
        name: "Gemini CLI",
        initial: "G",
        accent_color: "#60A5FA",
        processes: &[],
        command_tip: None,
        path_markers: &[r"\.gemini\settings.json", r"\.gemini\oauth_creds.json", r"\.gemini\gemini.md"],
    },
    AiToolSpec {
        id: "ollama",
        name: "Ollama models",
        initial: "O",
        accent_color: "#F59E0B",
        processes: &["ollama.exe", "ollama app.exe"],
        command_tip: Some("ollama rm <model>"),
        path_markers: &[r"\.ollama\models"],
    },
    AiToolSpec {
        id: "lmstudio",
        name: "LM Studio",
        initial: "L",
        accent_color: "#EC4899",
        processes: &["LM Studio.exe"],
        command_tip: None,
        path_markers: &[r"\.lmstudio\models", r"\.cache\lm-studio\models"],
    },
    AiToolSpec {
        id: "huggingface",
        name: "Hugging Face cache",
        initial: "H",
        accent_color: "#EAB308",
        processes: &[],
        command_tip: None,
        path_markers: &[r"\.cache\huggingface\hub"],
    },
];

fn bucket_note(safety: Safety, path_lower: &str) -> Option<String> {
    match safety {
        Safety::NotRecommended => Some("only on this PC".to_string()),
        Safety::Review if path_lower.contains("models") => Some("re-download needed".to_string()),
        _ => None,
    }
}

pub fn build_ai_tools(scan: &ScanResult) -> Vec<AiToolSummary> {
    let running = get_running_process_names();
    let mut results = Vec::new();

    for spec in AI_TOOL_SPECS {
        let mut buckets: Vec<AiToolBucket> = Vec::new();
        let mut seen_paths: HashSet<String> = HashSet::new();

        for item in &scan.items {
            let p_lower = item.path.to_lowercase();
            let matches_tool = spec
                .path_markers
                .iter()
                .any(|m| p_lower.contains(m));
            if !matches_tool {
                continue;
            }
            if seen_paths.insert(p_lower.clone()) {
                buckets.push(AiToolBucket {
                    item_id: item.id,
                    label: item.name.clone(),
                    safety: item.safety,
                    size_on_disk: item.size_on_disk,
                    note: bucket_note(item.safety, &p_lower),
                    path: item.path.clone(),
                });
            }
        }

        // Also check direct directory nodes (in case small review folders like antigravity-backup weren't emitted)
        for node in &scan.nodes {
            if !node.is_dir || node.size_on_disk == 0 {
                continue;
            }
            let p_lower = node.path.to_lowercase();
            let exact_marker = spec.path_markers.iter().any(|m| p_lower.ends_with(m.trim_end_matches('\\')));
            if !exact_marker {
                continue;
            }
            let already_covered = seen_paths
                .iter()
                .any(|sp| sp == &p_lower || sp.starts_with(&format!(r"{p_lower}\")) || p_lower.starts_with(&format!(r"{sp}\")));
            if !already_covered && seen_paths.insert(p_lower.clone()) {
                buckets.push(AiToolBucket {
                    item_id: node.id,
                    label: node.name.clone(),
                    safety: node.safety,
                    size_on_disk: node.size_on_disk,
                    note: bucket_note(node.safety, &p_lower),
                    path: node.path.clone(),
                });
            }
        }

        if buckets.is_empty() {
            continue;
        }

        buckets.sort_by_key(|b| std::cmp::Reverse(b.size_on_disk));

        // Total avoids double counting nested items if any
        let total: u64 = buckets.iter().map(|b| b.size_on_disk).sum();
        let proc_name = find_running_app(spec.processes, &running);
        let is_running = proc_name.is_some();

        results.push(AiToolSummary {
            id: spec.id.to_string(),
            name: spec.name.to_string(),
            initial: spec.initial.to_string(),
            accent_color: spec.accent_color.to_string(),
            running: is_running,
            process_name: proc_name,
            subtitle: None,
            total,
            command_tip: spec.command_tip.map(ToString::to_string),
            buckets,
        });
    }

    results.sort_by_key(|t| std::cmp::Reverse(t.total));
    results
}

#[tauri::command]
pub fn get_ai_tools(
    state: State<'_, AppState>,
    scan_id: String,
) -> Result<Vec<AiToolSummary>, AppError> {
    let scan = {
        let guard = state
            .scans
            .lock()
            .map_err(|e| AppError::Internal(format!("Scan lock poisoned: {e}")))?;
        guard
            .get(&scan_id)
            .cloned()
            .ok_or(AppError::ScanNotFound(scan_id))?
    };

    Ok(build_ai_tools(&scan))
}
