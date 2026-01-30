use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND};
use std::ptr::null_mut;
use windows_sys::Win32::System::ProcessStatus::GetModuleBaseNameW;
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_READ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

fn get_foreground_hwind() -> HWND {
    unsafe { GetForegroundWindow() }
}

fn get_pid_from_hwnd(hwnd: HWND) -> u32 {
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
    }
    pid
}

fn get_process_name(pid: u32) -> Option<String> {
    unsafe {
        let handle: HANDLE = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid);
        if handle == null_mut() {
            return None;
        }

        let mut buffer = [0u16; 260];
        let len = GetModuleBaseNameW(
            handle,
            null_mut(),
            buffer.as_mut_ptr(),
            buffer.len() as u32,
        ) as usize;

        CloseHandle(handle);

        if len == 0 {
            None
        } else {
            Some(String::from_utf16_lossy(&buffer[..len]))
        }
    }
}

pub fn get_active_app_name() -> Option<String> {
    let hwnd = get_foreground_hwind();
    if hwnd == null_mut() {
        return None;
    }
    let pid = get_pid_from_hwnd(hwnd);
    get_process_name(pid)
}
