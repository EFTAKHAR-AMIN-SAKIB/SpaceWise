use std::path::{Component, Path, PathBuf};

use crate::platform::windows::resolve_known_folder;

#[derive(Debug, Clone)]
pub struct PathResolver {
    pub user_profile: String,
    pub appdata: String,
    pub local_appdata: String,
    pub temp: String,
    pub windir: String,
    pub program_data: String,
    pub program_files: String,
    pub program_files_x86: String,
    pub system_drive: String,
    pub onedrive: Option<String>,
    pub downloads: String,
    pub pictures: String,
    pub videos: String,
    pub music: String,
    pub documents: String,
    pub desktop: String,
    pub users_dir: String,
    pub self_app_data: String,
    pub self_install_dir: Option<String>,
}

impl PathResolver {
    pub fn for_system() -> Self {
        let system_drive = env_or("SYSTEMDRIVE", "C:").to_lowercase();
        let user_profile = normalize_str(&env_or("USERPROFILE", r"C:\Users\Default"));
        let appdata = normalize_str(&env_or("APPDATA", &format!(r"{user_profile}\AppData\Roaming")));
        let local_appdata = normalize_str(&env_or(
            "LOCALAPPDATA",
            &format!(r"{user_profile}\AppData\Local"),
        ));
        let temp = normalize_str(&env_or("TEMP", &format!(r"{local_appdata}\Temp")));
        let windir = normalize_str(&env_or("WINDIR", &format!(r"{system_drive}\Windows")));
        let program_data =
            normalize_str(&env_or("PROGRAMDATA", &format!(r"{system_drive}\ProgramData")));
        let program_files = normalize_str(&env_or(
            "PROGRAMFILES",
            &format!(r"{system_drive}\Program Files"),
        ));
        let program_files_x86 = normalize_str(&env_or(
            "PROGRAMFILES(X86)",
            &format!(r"{system_drive}\Program Files (x86)"),
        ));
        let onedrive = std::env::var("OneDrive")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(|v| normalize_str(&v));

        let kf = |name: &str| -> String {
            resolve_known_folder(name)
                .map(|p| normalize_path(&p))
                .unwrap_or_else(|| format!(r"{user_profile}\{}", name.to_lowercase()))
        };

        let users_dir = Path::new(&user_profile)
            .parent()
            .map(normalize_path)
            .unwrap_or_else(|| format!(r"{system_drive}\users"));

        let self_app_data = format!(r"{local_appdata}\spacewise");
        let self_install_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(normalize_path));

        let downloads = kf("Downloads");
        let pictures = kf("Pictures");
        let videos = kf("Videos");
        let music = kf("Music");
        let documents = kf("Documents");
        let desktop = kf("Desktop");

        Self {
            user_profile,
            appdata,
            local_appdata,
            temp,
            windir,
            program_data,
            program_files,
            program_files_x86,
            system_drive,
            onedrive,
            downloads,
            pictures,
            videos,
            music,
            documents,
            desktop,
            users_dir,
            self_app_data,
            self_install_dir,
        }
    }

    pub fn for_sandbox(sandbox_root: &Path) -> Self {
        let root = normalize_path(sandbox_root);
        let profile = format!(r"{root}\fakeprofile");
        let appdata = format!(r"{profile}\appdata\roaming");
        let local_appdata = format!(r"{profile}\appdata\local");
        let temp = format!(r"{local_appdata}\temp");
        let windir = format!(r"{root}\fakewindows");
        let program_data = format!(r"{root}\fakeprogramdata");
        let program_files = format!(r"{root}\fakeprogramfiles");
        let program_files_x86 = format!(r"{root}\fakeprogramfilesx86");
        let system_drive = Path::new(&root)
            .components()
            .next()
            .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
            .unwrap_or_else(|| "c:".to_string());

        Self {
            user_profile: profile.clone(),
            appdata,
            local_appdata: local_appdata.clone(),
            temp,
            windir,
            program_data,
            program_files,
            program_files_x86,
            system_drive,
            onedrive: Some(format!(r"{profile}\onedrive")),
            downloads: format!(r"{profile}\downloads"),
            pictures: format!(r"{profile}\pictures"),
            videos: format!(r"{profile}\videos"),
            music: format!(r"{profile}\music"),
            documents: format!(r"{profile}\documents"),
            desktop: format!(r"{profile}\desktop"),
            users_dir: format!(r"{root}\fakeusers"),
            self_app_data: format!(r"{local_appdata}\spacewise"),
            self_install_dir: None,
        }
    }

    pub fn expand_pattern(&self, pattern: &str) -> Option<String> {
        let mut s = pattern.to_string();
        if s.contains("%ONEDRIVE%") {
            let od = self.onedrive.as_ref()?;
            s = replace_ci(&s, "%ONEDRIVE%", od);
        }

        let pairs: [(&str, &str); 14] = [
            ("%USERPROFILE%", &self.user_profile),
            ("%APPDATA%", &self.appdata),
            ("%LOCALAPPDATA%", &self.local_appdata),
            ("%TEMP%", &self.temp),
            ("%WINDIR%", &self.windir),
            ("%PROGRAMDATA%", &self.program_data),
            ("%PROGRAMFILES%", &self.program_files),
            ("%SYSTEMDRIVE%", &self.system_drive),
            ("{Downloads}", &self.downloads),
            ("{Pictures}", &self.pictures),
            ("{Videos}", &self.videos),
            ("{Music}", &self.music),
            ("{Documents}", &self.documents),
            ("{Desktop}", &self.desktop),
        ];

        for (token, val) in pairs {
            if s.to_lowercase().contains(&token.to_lowercase()) {
                s = replace_ci(&s, token, val);
            }
        }

        Some(normalize_str(&s))
    }
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn replace_ci(haystack: &str, needle: &str, replacement: &str) -> String {
    let lower_h = haystack.to_lowercase();
    let lower_n = needle.to_lowercase();
    let mut out = String::with_capacity(haystack.len());
    let mut i = 0;
    while let Some(pos) = lower_h[i..].find(&lower_n) {
        out.push_str(&haystack[i..i + pos]);
        out.push_str(replacement);
        i += pos + needle.len();
    }
    out.push_str(&haystack[i..]);
    out
}

/// Normalizes a filesystem path: strips `\\?\`, expands 8.3 short names when the path exists,
/// resolves `.` and `..`, replaces `/` with `\`, trims trailing `\` (except drive root), lowercases.
pub fn normalize_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let cleaned_raw = raw.replace('/', "\\");
    let stripped = cleaned_raw.strip_prefix(r"\\?\").unwrap_or(&cleaned_raw);

    // Try canonicalizing if the path (or its nearest existing ancestor) exists to resolve 8.3 names like PROGRA~1.
    let resolved_buf = if stripped.contains('~') {
        resolve_short_names(Path::new(stripped))
    } else {
        PathBuf::from(stripped)
    };

    lexical_norm_str(&resolved_buf)
}

fn resolve_short_names(path: &Path) -> PathBuf {
    if let Ok(canon) = std::fs::canonicalize(path) {
        return canon;
    }
    // Walk up until an existing ancestor is found, canonicalize it, and append the remainder.
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    let mut cur = Some(path);
    while let Some(p) = cur {
        if p.exists() {
            if let Ok(mut base) = std::fs::canonicalize(p) {
                for seg in tail.into_iter().rev() {
                    base.push(seg);
                }
                return base;
            }
            break;
        }
        if let Some(name) = p.file_name() {
            tail.push(name.to_os_string());
        }
        cur = p.parent();
    }
    path.to_path_buf()
}

pub fn normalize_str(s: &str) -> String {
    normalize_path(Path::new(s))
}

fn lexical_norm_str(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let mut stack: Vec<Component<'_>> = Vec::new();
    for comp in Path::new(stripped).components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(stack.last(), Some(Component::Normal(_))) {
                    stack.pop();
                }
            }
            c => stack.push(c),
        }
    }
    let mut out = PathBuf::new();
    for c in stack {
        out.push(c.as_os_str());
    }
    let mut s = out.to_string_lossy().replace('/', "\\").to_lowercase();
    if s.len() == 2 && s.ends_with(':') {
        s.push('\\');
    } else if s.len() > 3 && s.ends_with('\\') {
        s.pop();
    }
    s
}
