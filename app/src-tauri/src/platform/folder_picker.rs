//! The normal Windows "choose a folder" window.

use std::path::PathBuf;

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS,
    SIGDN_FILESYSPATH,
};

/// Blocks until the user picks a folder; `None` when they cancel.
/// `owner` is the window handle the dialog belongs to.
pub fn pick_folder(owner: Option<isize>) -> Option<PathBuf> {
    // The dialog needs its own single-threaded COM apartment.
    std::thread::spawn(move || {
        // SAFETY: COM is initialized on this fresh thread and balanced below.
        if unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_err() {
            return None;
        }
        let picked = show_dialog(owner.map(|h| HWND(h as *mut _))).ok();
        // SAFETY: balances the successful CoInitializeEx above.
        unsafe { CoUninitialize() };
        picked
    })
    .join()
    .ok()
    .flatten()
}

fn show_dialog(owner: Option<HWND>) -> windows::core::Result<PathBuf> {
    // SAFETY: plain COM calls on an interface created on this thread; the returned string is
    // copied and then freed with the allocator COM used for it.
    unsafe {
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        dialog.SetOptions(
            dialog.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST,
        )?;
        dialog.Show(owner)?;
        let raw = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = raw.to_string();
        CoTaskMemFree(Some(raw.0 as *const _));
        Ok(PathBuf::from(path.unwrap_or_default()))
    }
}
