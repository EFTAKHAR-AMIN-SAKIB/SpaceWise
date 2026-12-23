use std::path::Path;

use crate::rules::paths::{normalize_path, PathResolver};

/// Hard-coded system integrity guard. JSON rules can NEVER override this.
#[derive(Debug, Clone)]
pub struct HardGuard {
    resolver: PathResolver,
}

impl HardGuard {
    pub fn new(resolver: PathResolver) -> Self {
        Self { resolver }
    }

    pub fn is_locked(&self, path: &Path, is_reparse_point: bool) -> Option<&'static str> {
        if is_reparse_point {
            return Some("Reparse point or junction — SpaceWise skips these for safety.");
        }

        let norm = normalize_path(path);
        self.is_locked_normalized(&norm)
    }

    pub fn is_locked_normalized(&self, norm: &str) -> Option<&'static str> {
        // 1. Any drive root itself (e.g., "c:\")
        if is_drive_root(norm) {
            return Some("Drive root cannot be deleted.");
        }

        // 2. Root-level critical Windows entries on any drive
        if let Some(after_drive) = strip_drive_prefix(norm) {
            const ROOT_PROTECTED: &[&str] = &[
                "system volume information",
                "$recycle.bin",
                "recovery",
                "boot",
                "efi",
                "$winreagent",
                "pagefile.sys",
                "hiberfil.sys",
                "swapfile.sys",
            ];
            for entry in ROOT_PROTECTED {
                if after_drive == *entry || after_drive.starts_with(&format!(r"{entry}\")) {
                    return Some("Windows boot, recovery, or system file.");
                }
            }
            if after_drive.starts_with("dumpstack.log") {
                return Some("Windows kernel dump stack log.");
            }
        }

        // 3. SpaceWise own install folder and app data
        if is_same_or_inside(norm, &self.resolver.self_app_data) {
            return Some("SpaceWise application data.");
        }
        if let Some(ref install_dir) = self.resolver.self_install_dir {
            if is_same_or_inside(norm, install_dir) {
                return Some("SpaceWise installation folder.");
            }
        }

        // 4. Windows Credential stores (must always be locked)
        let cred_dirs = [
            format!(r"{}\microsoft\credentials", self.resolver.appdata),
            format!(r"{}\microsoft\credentials", self.resolver.local_appdata),
            format!(r"{}\microsoft\protect", self.resolver.appdata),
        ];
        for cred in &cred_dirs {
            if is_same_or_inside(norm, cred) {
                return Some("Windows Credential Manager store.");
            }
        }

        // 5. %WINDIR% except explicit in-code allowlist
        if is_same_or_inside(norm, &self.resolver.windir) {
            if self.is_windir_allowlisted(norm) {
                return None;
            }
            return Some("Windows system folder — needed for Windows to run.");
        }

        // 6. %PROGRAMFILES%, %PROGRAMFILES(X86)%, %PROGRAMDATA% except explicit allowlist
        if is_same_or_inside(norm, &self.resolver.program_files)
            || is_same_or_inside(norm, &self.resolver.program_files_x86)
        {
            return Some("Installed applications folder (Program Files).");
        }
        if is_same_or_inside(norm, &self.resolver.program_data) {
            if self.is_program_data_allowlisted(norm) {
                return None;
            }
            return Some("System ProgramData folder.");
        }

        // 7. Users root, current profile root, other users' profiles, and key user shell folders themselves
        if norm == self.resolver.users_dir || norm == self.resolver.user_profile {
            return Some("User profile root folder cannot be deleted.");
        }
        if is_strictly_inside(norm, &self.resolver.users_dir)
            && !is_same_or_inside(norm, &self.resolver.user_profile)
        {
            return Some("Another Windows user's profile folder.");
        }

        let protected_exact_folders = [
            self.resolver.desktop.as_str(),
            self.resolver.documents.as_str(),
            self.resolver.downloads.as_str(),
            self.resolver.pictures.as_str(),
            self.resolver.videos.as_str(),
            self.resolver.music.as_str(),
            self.resolver.appdata.as_str(),
            self.resolver.local_appdata.as_str(),
        ];
        if protected_exact_folders.contains(&norm) {
            return Some("Core user folder itself cannot be deleted (only items inside it).");
        }
        let user_appdata_root = format!(r"{}\appdata", self.resolver.user_profile);
        if norm == user_appdata_root {
            return Some("AppData root folder cannot be deleted.");
        }
        if let Some(ref od) = self.resolver.onedrive {
            if norm == od {
                return Some("OneDrive root folder cannot be deleted.");
            }
        }
        if let Some(rest) = norm.strip_prefix(&format!(r"{}\", self.resolver.user_profile)) {
            if !rest.contains('\\') && rest.starts_with("onedrive") {
                return Some("OneDrive root folder cannot be deleted.");
            }
        }

        // 8. Any folder that CONTAINS a protected folder: deleting it would delete that too
        // (e.g. AppData\Roaming\Microsoft holds the credential stores; D:\Data may hold a moved
        // Documents folder).
        if self.contains_protected_root(norm) {
            return Some("Contains a protected Windows, user, or SpaceWise folder.");
        }

        None
    }

    fn contains_protected_root(&self, norm: &str) -> bool {
        let r = &self.resolver;
        let roots = [
            r.windir.as_str(),
            &r.program_files,
            &r.program_files_x86,
            &r.program_data,
            &r.users_dir,
            &r.user_profile,
            &r.desktop,
            &r.documents,
            &r.downloads,
            &r.pictures,
            &r.videos,
            &r.music,
            &r.appdata,
            &r.local_appdata,
            &r.self_app_data,
        ];
        let optional = [r.onedrive.as_deref(), r.self_install_dir.as_deref()];
        roots
            .into_iter()
            .chain(optional.into_iter().flatten())
            .any(|root| is_strictly_inside(root, norm))
            // Credential stores live in Microsoft\Credentials and Microsoft\Protect.
            || norm == format!(r"{}\microsoft", r.appdata)
            || norm == format!(r"{}\microsoft", r.local_appdata)
    }

    fn is_windir_allowlisted(&self, norm: &str) -> bool {
        let w = &self.resolver.windir;
        let temp_root = format!(r"{w}\temp");
        let minidump_root = format!(r"{w}\minidump");
        let memory_dmp = format!(r"{w}\memory.dmp");
        let wu_download = format!(r"{w}\softwaredistribution\download");
        let do_cache = format!(
            r"{w}\serviceprofiles\networkservice\appdata\local\microsoft\windows\deliveryoptimization\cache"
        );

        is_strictly_inside(norm, &temp_root)
            || is_same_or_inside(norm, &minidump_root)
            || norm == memory_dmp
            || is_strictly_inside(norm, &wu_download)
            || is_strictly_inside(norm, &do_cache)
    }

    fn is_program_data_allowlisted(&self, norm: &str) -> bool {
        let pd = &self.resolver.program_data;
        let wer_archive = format!(r"{pd}\microsoft\windows\wer\reportarchive");
        let wer_queue = format!(r"{pd}\microsoft\windows\wer\reportqueue");
        is_strictly_inside(norm, &wer_archive) || is_strictly_inside(norm, &wer_queue)
    }
}

fn is_drive_root(norm: &str) -> bool {
    let bytes = norm.as_bytes();
    bytes.len() == 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\'
}

fn strip_drive_prefix(norm: &str) -> Option<&str> {
    let bytes = norm.as_bytes();
    if bytes.len() > 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\'
    {
        Some(&norm[3..])
    } else {
        None
    }
}

fn is_same_or_inside(path: &str, root: &str) -> bool {
    !root.is_empty() && (path == root || path.starts_with(&format!(r"{root}\")))
}

fn is_strictly_inside(path: &str, root: &str) -> bool {
    !root.is_empty()
        && path
            .strip_prefix(root)
            .is_some_and(|rest| rest.starts_with('\\'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_resolver() -> PathResolver {
        PathResolver {
            user_profile: r"c:\users\rahim".into(),
            appdata: r"c:\users\rahim\appdata\roaming".into(),
            local_appdata: r"c:\users\rahim\appdata\local".into(),
            temp: r"c:\users\rahim\appdata\local\temp".into(),
            windir: r"c:\windows".into(),
            program_data: r"c:\programdata".into(),
            program_files: r"c:\program files".into(),
            program_files_x86: r"c:\program files (x86)".into(),
            system_drive: "c:".into(),
            onedrive: Some(r"c:\users\rahim\onedrive".into()),
            downloads: r"c:\users\rahim\downloads".into(),
            pictures: r"c:\users\rahim\pictures".into(),
            videos: r"c:\users\rahim\videos".into(),
            music: r"c:\users\rahim\music".into(),
            documents: r"c:\users\rahim\documents".into(),
            desktop: r"c:\users\rahim\desktop".into(),
            users_dir: r"c:\users".into(),
            self_app_data: r"c:\users\rahim\appdata\local\spacewise".into(),
            self_install_dir: Some(r"c:\program files\spacewise".into()),
        }
    }

    #[test]
    fn test_locked_system_paths_and_roots() {
        let guard = HardGuard::new(test_resolver());
        let locked_cases = [
            r"C:\",
            r"D:\",
            r"C:\System Volume Information\tracking.log",
            r"C:\$Recycle.Bin\S-1-5-21",
            r"C:\Recovery\WindowsRE",
            r"C:\Boot\BCD",
            r"C:\EFI\Microsoft",
            r"C:\$WinREAgent",
            r"C:\pagefile.sys",
            r"C:\hiberfil.sys",
            r"C:\swapfile.sys",
            r"C:\DumpStack.log.tmp",
            r"C:\Windows",
            r"C:\Windows\System32\kernel32.dll",
            r"C:\Windows\Temp",
            r"C:\Program Files\Git\bin\git.exe",
            r"C:\Program Files (x86)\Common Files",
            r"C:\ProgramData\Microsoft\Windows\Start Menu",
            r"C:\Users",
            r"C:\Users\Rahim",
            r"C:\Users\OtherUser\Desktop\notes.txt",
            r"C:\Users\Rahim\Desktop",
            r"C:\Users\Rahim\Documents",
            r"C:\Users\Rahim\Downloads",
            r"C:\Users\Rahim\Pictures",
            r"C:\Users\Rahim\Videos",
            r"C:\Users\Rahim\Music",
            r"C:\Users\Rahim\AppData",
            r"C:\Users\Rahim\AppData\Roaming",
            r"C:\Users\Rahim\AppData\Local",
            r"C:\Users\Rahim\OneDrive",
            r"C:\Users\Rahim\AppData\Roaming\Microsoft\Credentials\cred",
            r"C:\Users\Rahim\AppData\Local\Microsoft\Credentials\cred",
            r"C:\Users\Rahim\AppData\Roaming\Microsoft\Protect\key",
            r"C:\Users\Rahim\AppData\Local\SpaceWise\spacewise.db",
        ];
        for p in locked_cases {
            assert!(
                guard.is_locked(Path::new(p), false).is_some(),
                "Expected LOCKED for {p}"
            );
        }
    }

    #[test]
    fn test_allowlisted_windows_and_user_contents() {
        let guard = HardGuard::new(test_resolver());
        let allowed_cases = [
            r"C:\Windows\Temp\abc.tmp",
            r"C:\Windows\Minidump\010126-01.dmp",
            r"C:\Windows\MEMORY.DMP",
            r"C:\Windows\SoftwareDistribution\Download\pkg.cab",
            r"C:\Windows\ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache\123",
            r"C:\ProgramData\Microsoft\Windows\WER\ReportArchive\AppCrash_1",
            r"C:\ProgramData\Microsoft\Windows\WER\ReportQueue\AppCrash_2",
            r"C:\Users\Rahim\Downloads\setup.exe",
            r"C:\Users\Rahim\AppData\Local\Temp\old.tmp",
        ];
        for p in allowed_cases {
            assert!(
                guard.is_locked(Path::new(p), false).is_none(),
                "Expected ALLOWED for {p}"
            );
        }
    }

    #[test]
    fn test_folder_containing_a_protected_folder_is_locked() {
        let mut resolver = test_resolver();
        resolver.documents = r"d:\data\my documents".into();
        resolver.self_install_dir = Some(r"e:\tools\spacewise".into());
        let guard = HardGuard::new(resolver);
        for p in [
            r"C:\Users\Rahim\AppData\Roaming\Microsoft",
            r"C:\Users\Rahim\AppData\Local\Microsoft",
            r"D:\Data",
            r"E:\Tools",
        ] {
            assert!(guard.is_locked(Path::new(p), false).is_some(), "Expected LOCKED for {p}");
        }
        for p in [
            r"D:\Data\my documents\old",
            r"D:\Data2",
            r"C:\Users\Rahim\AppData\Local\Microsoft\Windows\WER",
        ] {
            assert!(guard.is_locked(Path::new(p), false).is_none(), "Expected ALLOWED for {p}");
        }
    }

    #[test]
    fn test_path_tricks_traversal_case_trailing_unc_short83_and_reparse() {
        let guard = HardGuard::new(test_resolver());
        assert!(guard
            .is_locked(Path::new(r"\\?\c:\WiNdOwS\System32\"), false)
            .is_some());
        assert!(guard
            .is_locked(Path::new(r"C:\Windows\Temp\..\..\Windows\System32\cmd.exe"), false)
            .is_some());
        assert!(guard
            .is_locked(Path::new(r"C:\Users\Rahim\Downloads\ok.zip"), true)
            .is_some());
        // Short 8.3 path resolution on real Windows if C:\Program Files exists
        let short_pf = Path::new(r"C:\PROGRA~1\Common Files");
        if Path::new(r"C:\Program Files").exists() {
            assert!(guard.is_locked(short_pf, false).is_some());
        }
    }

    #[test]
    fn test_user_data_is_not_in_guard() {
        let guard = HardGuard::new(test_resolver());
        let not_locked = [
            r"D:\Projects\my-app",
            r"D:\Projects\my-app\.git",
            r"D:\Projects\my-app\.env",
            r"C:\Users\Rahim\.ssh\id_rsa",
            r"C:\Users\Rahim\.gemini\antigravity\conversations\a.pb",
            r"C:\Users\Rahim\AppData\Local\Docker\wsl\disk\docker_data.vhdx",
        ];
        for p in not_locked {
            assert!(
                guard.is_locked(Path::new(p), false).is_none(),
                "User data should NOT be locked by guard: {p}"
            );
        }
    }
}
