//! Name-based helpers: what kind of app is this, how safe is removing it,
//! and which folder names belong to it (for leftover matching).

use crate::apps::model::{AppKind, AppLockReason};
use crate::models::Safety;

/// Shared components other software depends on. Removing them can break other apps.
const RUNTIME_MARKERS: &[&str] = &[
    "visual c++",
    "redistributable",
    ".net framework",
    ".net runtime",
    ".net desktop runtime",
    "windows desktop runtime",
    "asp.net core",
    "microsoft .net",
    "webview2",
    "directx",
    "windows software development kit",
    "windows sdk",
    "vulkan runtime",
    "microsoft update health",
    "gameinput",
    "microsoft edge",
    "openal",
    "physx",
    "visual studio installer",
    "vs_",
    "microsoft windows desktop",
    "application verifier",
    "universal crt",
];

/// Hardware drivers and vendor control software.
const DRIVER_MARKERS: &[&str] = &[
    "driver",
    "chipset",
    "nvidia",
    "geforce",
    "realtek",
    "intel(r)",
    "intel® ",
    "intel management engine",
    "amd software",
    "radeon",
    "synaptics",
    "dolby",
    "bluetooth",
    "thunderbolt",
    "firmware",
    "touchpad",
    "precision touchpad",
];

/// Programming tools projects may depend on.
const DEV_TOOL_MARKERS: &[&str] = &[
    "node.js",
    "python",
    "git version",
    "git for windows",
    "github desktop",
    "visual studio",
    "rustup",
    "rust ",
    "docker",
    "java",
    "jdk",
    "openjdk",
    "android studio",
    "cmake",
    "llvm",
    "go programming",
    "powershell 7",
    "windows terminal",
    "wsl",
    "msys2",
    "mingw",
    "postgresql",
    "mysql",
    "mongodb",
    "redis",
    "dotnet sdk",
    ".net sdk",
    "flutter",
    "dart sdk",
    "ruby",
    "php",
    "nvm for windows",
];

pub fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

/// Decides the kind of app from its name and publisher.
pub fn classify_kind(name: &str, publisher: Option<&str>) -> AppKind {
    let n = name.to_lowercase();
    let p = publisher.unwrap_or_default().to_lowercase();
    if contains_any(&n, RUNTIME_MARKERS) {
        return AppKind::Runtime;
    }
    let driver_publisher = [
        "nvidia",
        "realtek",
        "intel",
        "advanced micro devices",
        "synaptics",
        "elan",
    ]
    .iter()
    .any(|v| p.contains(v));
    if contains_any(&n, DRIVER_MARKERS) || (driver_publisher && !n.contains("studio")) {
        return AppKind::Driver;
    }
    let exact = normalize_token(&clean_display_name(name));
    if contains_any(&n, DEV_TOOL_MARKERS)
        || matches!(exact.as_str(), "git" | "go" | "deno" | "bun" | "nvm")
    {
        return AppKind::DevTool;
    }
    AppKind::App
}

/// Safety level for uninstalling: never "Safe" (removing an app is always the user's call).
pub fn app_safety(kind: AppKind, lock: Option<AppLockReason>) -> Safety {
    if lock.is_some() {
        return Safety::Locked;
    }
    match kind {
        AppKind::Runtime | AppKind::Driver => Safety::NotRecommended,
        AppKind::DevTool | AppKind::App => Safety::Review,
    }
}

/// Words that are far too generic to identify one app's folder.
const GENERIC_TOKENS: &[&str] = &[
    "app",
    "apps",
    "application",
    "applications",
    "bin",
    "lib",
    "current",
    "common",
    "commonfiles",
    "shared",
    "data",
    "cache",
    "caches",
    "config",
    "settings",
    "temp",
    "tmp",
    "logs",
    "log",
    "backup",
    "backups",
    "files",
    "documents",
    "desktop",
    "music",
    "pictures",
    "videos",
    "downloads",
    "programs",
    "program",
    "packages",
    "package",
    "runtime",
    "runtimes",
    "sdk",
    "tools",
    "tool",
    "update",
    "updates",
    "updater",
    "helper",
    "service",
    "services",
    "launcher",
    "setup",
    "installer",
    "install",
    "uninstall",
    "users",
    "user",
    "local",
    "roaming",
    "locallow",
    "plugins",
    "extensions",
    "drive",
    "player",
    "studio",
    "manager",
    "client",
    "notes",
    "browser",
    "editor",
    "viewer",
    "microsoft",
    "windows",
    "google",
    "apple",
    "adobe",
    "mozilla",
    "intel",
    "nvidia",
    "amd",
    "realtek",
    "oracle",
    "jetbrains",
    "autodesk",
    "valve",
    "programdata",
    "programfiles",
    "programfilesx86",
    "appdata",
    "default",
    "public",
    "software",
    "system",
    "system32",
    "x64",
    "x86",
    "win64",
    "win32",
    "64bit",
    "32bit",
];

/// Lowercase, letters and digits only ("7-Zip" → "7zip", "Mozilla Firefox" → "mozillafirefox").
pub fn normalize_token(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// True when a normalized token is specific enough to identify an app's folder.
pub fn is_specific_token(token: &str) -> bool {
    token.chars().count() >= 3
        && !GENERIC_TOKENS.contains(&token)
        && !token.chars().all(|c| c.is_ascii_digit())
}

/// True for folder names like "1.2.3", "app-1.0.9", "v20": version folders, not app names.
pub fn is_version_like(name: &str) -> bool {
    let lower = name.to_lowercase();
    let trimmed = lower
        .trim_start_matches("app-")
        .trim_start_matches('v')
        .trim_start_matches("version");
    !trimmed.is_empty()
        && trimmed.chars().next().is_some_and(|c| c.is_ascii_digit())
        && trimmed
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == '_')
}

/// Strips version numbers, "(64-bit)", "x64", "en-US" etc. from a display name.
/// "7-Zip 23.01 (x64)" → "7-Zip", "Zoom Workplace (64-bit)" → "Zoom Workplace".
pub fn clean_display_name(name: &str) -> String {
    // Drop anything in parentheses or brackets.
    let mut no_parens = String::with_capacity(name.len());
    let mut depth = 0i32;
    for c in name.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 => no_parens.push(c),
            _ => {}
        }
    }
    const NOISE: &[&str] = &[
        "x64", "x86", "64-bit", "32-bit", "64bit", "32bit", "amd64", "arm64", "win64", "win32",
        "en-us", "en-gb", "(user)", "version", "setup",
    ];
    let words: Vec<&str> = no_parens
        .split_whitespace()
        .filter(|w| {
            let lw = w.to_lowercase();
            let lw = lw.trim_matches(|c: char| c == ',' || c == '-' || c == '–');
            !NOISE.contains(&lw) && !is_version_like(lw) && !lw.is_empty()
        })
        .collect();
    words.join(" ").trim().to_string()
}

/// Strips "Inc.", "LLC", "Corporation"… from a publisher name, then normalizes it.
pub fn publisher_token(publisher: &str) -> Option<String> {
    const SUFFIXES: &[&str] = &[
        "inc",
        "inc.",
        "llc",
        "ltd",
        "ltd.",
        "limited",
        "corp",
        "corp.",
        "corporation",
        "gmbh",
        "co",
        "co.",
        "s.a.",
        "b.v.",
        "pty",
        "ag",
        "plc",
        "software",
        "technologies",
        "technology",
        "foundation",
        "project",
        "team",
        "contributors",
        "developers",
        "lp",
        "s.r.o.",
        "srl",
        "oy",
        "ab",
        "sas",
        "kk",
    ];
    let words: Vec<String> = publisher
        .split(|c: char| c.is_whitespace() || c == ',')
        .map(str::to_lowercase)
        .filter(|w| !w.is_empty() && !SUFFIXES.contains(&w.as_str()))
        .collect();
    let token = normalize_token(&words.join(" "));
    (token.chars().count() >= 3).then_some(token)
}

/// Normalized folder names that identify this app.
/// Returns (strong tokens, weaker tokens): strong = full name / install folder name,
/// weaker = name with the publisher prefix removed ("Mozilla Firefox" → "firefox").
pub fn app_tokens(
    name: &str,
    publisher: Option<&str>,
    install_leaf: Option<&str>,
) -> (Vec<String>, Vec<String>) {
    let mut strong: Vec<String> = Vec::new();
    let mut weak: Vec<String> = Vec::new();
    let cleaned = clean_display_name(name);
    let full = normalize_token(&cleaned);
    if is_specific_token(&full) {
        strong.push(full.clone());
    }
    if let Some(leaf) = install_leaf {
        let t = normalize_token(leaf);
        if is_specific_token(&t) && !strong.contains(&t) {
            strong.push(t);
        }
    }
    if let Some(pub_tok) = publisher.and_then(publisher_token) {
        if let Some(rest) = full.strip_prefix(&pub_tok) {
            if rest.chars().count() >= 4
                && is_specific_token(rest)
                && !strong.iter().any(|s| s == rest)
            {
                weak.push(rest.to_string());
            }
        }
    }
    (strong, weak)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kind_and_safety() {
        assert_eq!(
            classify_kind(
                "Microsoft Visual C++ 2015-2022 Redistributable (x64)",
                Some("Microsoft Corporation")
            ),
            AppKind::Runtime
        );
        assert_eq!(
            classify_kind("NVIDIA Graphics Driver 551.23", Some("NVIDIA Corporation")),
            AppKind::Driver
        );
        assert_eq!(
            classify_kind("Node.js", Some("Node.js Foundation")),
            AppKind::DevTool
        );
        assert_eq!(
            classify_kind("Git", Some("The Git Development Community")),
            AppKind::DevTool
        );
        assert_eq!(classify_kind("Discord", Some("Discord Inc.")), AppKind::App);
        assert_eq!(
            classify_kind("VLC media player", Some("VideoLAN")),
            AppKind::App
        );
        assert_eq!(app_safety(AppKind::Runtime, None), Safety::NotRecommended);
        assert_eq!(app_safety(AppKind::App, None), Safety::Review);
        assert_eq!(
            app_safety(AppKind::App, Some(AppLockReason::NoRemove)),
            Safety::Locked
        );
    }

    #[test]
    fn test_clean_name_and_tokens() {
        assert_eq!(clean_display_name("7-Zip 23.01 (x64)"), "7-Zip");
        assert_eq!(
            clean_display_name("Zoom Workplace (64-bit)"),
            "Zoom Workplace"
        );
        assert_eq!(
            clean_display_name("Mozilla Firefox (x64 en-US)"),
            "Mozilla Firefox"
        );
        assert_eq!(clean_display_name("Notepad++ 8.6.2 x64"), "Notepad++");
        assert_eq!(normalize_token("7-Zip"), "7zip");
        assert!(is_version_like("app-1.0.9"));
        assert!(is_version_like("23.01"));
        assert!(!is_version_like("7-Zip"));
        assert_eq!(publisher_token("Discord Inc.").as_deref(), Some("discord"));
        assert_eq!(publisher_token("Mozilla").as_deref(), Some("mozilla"));

        let (strong, weak) = app_tokens(
            "Mozilla Firefox (x64 en-US)",
            Some("Mozilla"),
            Some("Mozilla Firefox"),
        );
        assert_eq!(strong, vec!["mozillafirefox".to_string()]);
        assert_eq!(weak, vec!["firefox".to_string()]);

        // Generic words are never used as tokens.
        let (strong, weak) = app_tokens("Notes", None, Some("Application"));
        assert!(strong.is_empty() && weak.is_empty());
        assert!(!is_specific_token("microsoft"));
        assert!(!is_specific_token("12345"));
    }
}
