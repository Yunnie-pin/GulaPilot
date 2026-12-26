use crate::{open::with_com, say};
use windows::Win32::{
    Foundation::{GlobalFree, HANDLE},
    Media::Audio::{Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender},
    System::{
        Com::{CLSCTX_ALL, CoCreateInstance},
        DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
        Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
        Ole::CF_UNICODETEXT,
        Power::SetSuspendState,
        Shutdown::LockWorkStation,
    },
};
use windows::core::Result;

const CLIPBOARD_ATTEMPTS: u32 = 10;

fn explain(error: windows::core::Error) -> String {
    say!("Windows menolaknya: {}", "Windows refused: {}", error.message())
}

pub fn set_volume(percent: i64) -> std::result::Result<(), String> {
    let set = || unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let speaker = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let volume: IAudioEndpointVolume = speaker.Activate(CLSCTX_ALL, None)?;
        volume.SetMasterVolumeLevelScalar(percent as f32 / 100.0, std::ptr::null())?;
        volume.SetMute(percent == 0, std::ptr::null())
    };
    with_com(set).map_err(explain)
}

pub fn set_clipboard(text: &str) -> std::result::Result<(), String> {
    // Another program may hold the clipboard for a moment.
    let open = || {
        (0..CLIPBOARD_ATTEMPTS).any(|_| {
            let opened = unsafe { OpenClipboard(None) }.is_ok();
            if !opened {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            opened
        })
    };
    if !open() {
        return Err(say!("Papan klip sedang dipakai aplikasi lain", "Another app is using the clipboard"));
    }
    let result = unsafe { EmptyClipboard() }.and_then(|()| put_on_clipboard(text));
    let _ = unsafe { CloseClipboard() };
    result.map_err(explain)
}

fn put_on_clipboard(text: &str) -> Result<()> {
    let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        let memory = GlobalAlloc(GMEM_MOVEABLE, size_of_val(text.as_slice()))?;
        let start = GlobalLock(memory).cast::<u16>();
        if !start.is_null() {
            start.copy_from_nonoverlapping(text.as_ptr(), text.len());
            let _ = GlobalUnlock(memory);
        }
        // Once it is on the clipboard, the memory belongs to Windows.
        SetClipboardData(CF_UNICODETEXT.0.into(), Some(HANDLE(memory.0))).map(drop).inspect_err(|_| {
            let _ = GlobalFree(Some(memory));
        })
    }
}

pub fn lock_screen() -> std::result::Result<(), String> {
    unsafe { LockWorkStation() }.map_err(explain)
}

pub fn sleep() -> std::result::Result<(), String> {
    let slept = unsafe { SetSuspendState(false, false, false) };
    slept.then_some(()).ok_or_else(|| explain(windows::core::Error::from_thread()))
}
