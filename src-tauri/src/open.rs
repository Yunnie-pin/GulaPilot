use crate::say;
use windows::{
    Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize},
        UI::{
            Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::HSTRING,
};

pub fn open(target: &str) -> Result<(), String> {
    let file = HSTRING::from(target);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpFile: windows::core::PCWSTR(file.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };

    let result = with_com(|| unsafe { ShellExecuteExW(&mut info) });
    result.map_err(|error| say!("{} tidak bisa dibuka: {}", "{} cannot be opened: {}", target, error.message()))
}

/// Many parts of Windows only work on a thread that has started COM.
pub fn with_com<T>(work: impl FnOnce() -> T) -> T {
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
    let result = work();
    if com.is_ok() {
        unsafe { CoUninitialize() };
    }
    result
}

#[cfg(test)]
mod tests {
    use super::open;
    use std::{env, fs, process, thread, time::Duration};

    #[test]
    fn runs_the_target() {
        let dir = env::temp_dir();
        let marker = dir.join(format!("gulapilot-{}.txt", process::id()));
        let script = dir.join(format!("gulapilot-{}.cmd", process::id()));
        fs::write(&script, format!("@echo ok>\"{}\"", marker.display())).unwrap();

        open(script.to_str().unwrap()).unwrap();
        let ran = (0..50).any(|_| {
            thread::sleep(Duration::from_millis(100));
            marker.exists()
        });

        let _ = fs::remove_file(script);
        let _ = fs::remove_file(marker);
        assert!(ran);
    }

    #[test]
    fn reports_a_missing_target() {
        let error = open("gulapilot-tidak-ada.exe").unwrap_err();
        assert!(error.contains("gulapilot-tidak-ada.exe"), "{error}");
    }
}
