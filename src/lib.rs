
// (C) 2026 LIMBUS FOUNDATION & COMMUNITY | RHYAN EDUARDO | MIT LICENSE

#[macro_use]
extern crate napi_derive;

use napi::bindgen_prelude::*;
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::null_mut;
use std::sync::{Mutex, OnceLock};

use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop,
    EnumWindows,
    GetClassNameW,
    GetForegroundWindow,
    GetWindowPlacement,
    GetWindowRect,
    GetWindowTextLengthW,
    GetWindowTextW,
    GetWindowThreadProcessId,
    IsIconic,
    IsWindow,
    IsWindowVisible,
    IsZoomed,
    PostMessageW,
    SetForegroundWindow,
    SetWindowPlacement,
    SetWindowPos,
    ShowWindow,
    SWP_NOACTIVATE,
    SWP_NOMOVE,
    SWP_NOSIZE,
    SWP_NOZORDER,
    SW_MAXIMIZE,
    SW_MINIMIZE,
    SW_RESTORE,
    WINDOWPLACEMENT,
    WM_CLOSE,
};

// ---------------------------------------------------------------------------
// TYPES
// ---------------------------------------------------------------------------

#[napi(object)]
pub struct WindowPosition {
    pub x: i32,
    pub y: i32,
}

#[napi(object)]
pub struct WindowSize {
    pub width: i32,
    pub height: i32,
}

#[napi(object)]
pub struct WindowInfo {
    pub handle: i64,
    pub title: String,
    pub class_name: String,
    pub process_id: u32,
    pub executable_path: Option<String>,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    // "normal" | "maximized" | "minimized"
    pub state: String,
    pub visible: bool,
    pub focused: bool,
}

// ---------------------------------------------------------------------------
// UTIL
// ---------------------------------------------------------------------------

fn to_hwnd(handle: i64) -> HWND {
    handle as isize as HWND
}

fn from_hwnd(hwnd: HWND) -> i64 {
    hwnd as isize as i64
}

fn win_error(action: &str) -> Error {
    Error::from_reason(format!("{action} falhou (codigo {})", unsafe { GetLastError() }))
}

fn valid_hwnd(handle: i64) -> Result<HWND> {
    let hwnd = to_hwnd(handle);

    if hwnd.is_null() || unsafe { IsWindow(hwnd) } == 0 {
        return Err(Error::from_reason(format!("Janela invalida: {handle}")));
    }

    Ok(hwnd)
}

fn placement_of(hwnd: HWND) -> Result<WINDOWPLACEMENT> {
    let mut placement: WINDOWPLACEMENT = unsafe { zeroed() };

    placement.length = size_of::<WINDOWPLACEMENT>() as u32;

    if unsafe { GetWindowPlacement(hwnd, &mut placement) } == 0 {
        return Err(win_error("GetWindowPlacement"));
    }

    Ok(placement)
}

fn raw_rect(hwnd: HWND) -> Result<RECT> {
    if unsafe { IsIconic(hwnd) } != 0 {
        return Ok(placement_of(hwnd)?.rcNormalPosition);
    }

    let mut rect: RECT = unsafe { zeroed() };

    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return Err(win_error("GetWindowRect"));
    }

    Ok(rect)
}

#[derive(Clone, Copy, Default)]
struct Insets {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

static INSETS_CACHE: OnceLock<Mutex<HashMap<isize, Insets>>> = OnceLock::new();

fn measure_insets(hwnd: HWND) -> Option<Insets> {
    if unsafe { IsIconic(hwnd) } != 0 {
        return None;
    }

    let mut rect: RECT = unsafe { zeroed() };
    let mut frame: RECT = unsafe { zeroed() };

    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return None;
    }

    let result = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut frame as *mut RECT as *mut c_void,
            size_of::<RECT>() as u32,
        )
    };

    if result != 0 {
        return None;
    }

    Some(Insets {
        left: frame.left - rect.left,
        top: frame.top - rect.top,
        right: rect.right - frame.right,
        bottom: rect.bottom - frame.bottom,
    })
}

fn insets_of(hwnd: HWND) -> Insets {
    let cache = INSETS_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = hwnd as isize;

    if let Some(insets) = measure_insets(hwnd) {
        if unsafe { IsZoomed(hwnd) } == 0 {
            cache.lock().unwrap().insert(key, insets);
        }

        return insets;
    }

    cache.lock().unwrap().get(&key).copied().unwrap_or_default()
}

fn read_rect(hwnd: HWND) -> Result<RECT> {
    let raw = raw_rect(hwnd)?;
    let insets = insets_of(hwnd);

    Ok(RECT {
        left: raw.left + insets.left,
        top: raw.top + insets.top,
        right: raw.right - insets.right,
        bottom: raw.bottom - insets.bottom,
    })
}

fn apply_bounds(hwnd: HWND, position: Option<(i32, i32)>, size: Option<(i32, i32)>) -> Result<()> {
    let insets = insets_of(hwnd);

    if unsafe { IsIconic(hwnd) } != 0 {
        let mut placement = placement_of(hwnd)?;
        let rect = placement.rcNormalPosition;
        let (x, y) = position.unwrap_or((rect.left + insets.left, rect.top + insets.top));
        let (width, height) = size.unwrap_or((rect.right - rect.left - insets.left - insets.right, rect.bottom - rect.top - insets.top - insets.bottom));

        placement.rcNormalPosition = RECT {
            left: x - insets.left,
            top: y - insets.top,
            right: x + width + insets.right,
            bottom: y + height + insets.bottom,
        };

        if unsafe { SetWindowPlacement(hwnd, &placement) } == 0 {
            return Err(win_error("SetWindowPlacement"));
        }

        return Ok(());
    }

    let mut flags = SWP_NOZORDER | SWP_NOACTIVATE;

    if position.is_none() {
        flags |= SWP_NOMOVE;
    }

    if size.is_none() {
        flags |= SWP_NOSIZE;
    }

    let (x, y) = position.map(|(x, y)| (x - insets.left, y - insets.top)).unwrap_or((0, 0));
    let (width, height) = size.map(|(width, height)| (width + insets.left + insets.right, height + insets.top + insets.bottom)).unwrap_or((0, 0));

    if unsafe { SetWindowPos(hwnd, null_mut(), x, y, width, height, flags) } == 0 {
        return Err(win_error("SetWindowPos"));
    }

    Ok(())
}

fn state_of(hwnd: HWND) -> &'static str {
    if unsafe { IsIconic(hwnd) } != 0 {
        "minimized"
    } else if unsafe { IsZoomed(hwnd) } != 0 {
        "maximized"
    } else {
        "normal"
    }
}

fn title_of(hwnd: HWND) -> String {
    let length = unsafe { GetWindowTextLengthW(hwnd) };

    if length <= 0 {
        return String::new();
    }

    let mut buffer = vec![0u16; length as usize + 1];
    let copied = unsafe { GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };

    String::from_utf16_lossy(&buffer[..copied.max(0) as usize])
}

fn class_of(hwnd: HWND) -> String {
    let mut buffer = [0u16; 256];
    let copied = unsafe { GetClassNameW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };

    String::from_utf16_lossy(&buffer[..copied.max(0) as usize])
}

fn is_cloaked(hwnd: HWND) -> bool {
    let mut cloaked: u32 = 0;

    let result = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED as u32,
            &mut cloaked as *mut u32 as *mut c_void,
            size_of::<u32>() as u32,
        )
    };

    result == 0 && cloaked != 0
}

fn is_listed(hwnd: HWND) -> bool {
    let visible = unsafe { IsWindowVisible(hwnd) } != 0;
    let has_title = unsafe { GetWindowTextLengthW(hwnd) } > 0;

    visible && has_title && !is_cloaked(hwnd) && class_of(hwnd) != "Progman"
}

fn executable_path_of(process_id: u32) -> Option<String> {
    if process_id == 0 {
        return None;
    }

    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process_id) };

    if process.is_null() {
        return None;
    }

    let mut buffer = vec![0u16; 32768];
    let mut size = buffer.len() as u32;
    let ok = unsafe { QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut size) };

    unsafe { CloseHandle(process) };

    if ok == 0 {
        return None;
    }

    Some(String::from_utf16_lossy(&buffer[..size as usize]))
}

fn build_info(hwnd: HWND) -> Result<WindowInfo> {
    let rect = read_rect(hwnd)?;
    let mut process_id: u32 = 0;

    unsafe { GetWindowThreadProcessId(hwnd, &mut process_id) };

    Ok(WindowInfo {
        handle: from_hwnd(hwnd),
        title: title_of(hwnd),
        class_name: class_of(hwnd),
        process_id,
        executable_path: executable_path_of(process_id),
        x: rect.left,
        y: rect.top,
        width: rect.right - rect.left,
        height: rect.bottom - rect.top,
        state: state_of(hwnd).to_string(),
        visible: unsafe { IsWindowVisible(hwnd) } != 0,
        focused: unsafe { GetForegroundWindow() } == hwnd,
    })
}

unsafe extern "system" fn collect_window(hwnd: HWND, lparam: LPARAM) -> i32 {
    let handles = &mut *(lparam as *mut Vec<HWND>);

    handles.push(hwnd);

    1
}

// ---------------------------------------------------------------------------
// API NAPI
// ---------------------------------------------------------------------------

#[napi]
pub struct WindowBound {
    _reserved: bool,
}

#[napi]
impl WindowBound {
    #[napi(constructor)]
    pub fn new() -> Result<Self> {
        Ok(Self { _reserved: true })
    }

    #[napi]
    pub fn get_position(&self, handle: i64) -> Result<WindowPosition> {
        let rect = read_rect(valid_hwnd(handle)?)?;

        Ok(WindowPosition { x: rect.left, y: rect.top })
    }

    #[napi]
    pub fn set_position(&self, handle: i64, x: i32, y: i32) -> Result<()> {
        apply_bounds(valid_hwnd(handle)?, Some((x, y)), None)
    }

    #[napi]
    pub fn get_size(&self, handle: i64) -> Result<WindowSize> {
        let rect = read_rect(valid_hwnd(handle)?)?;

        Ok(WindowSize { width: rect.right - rect.left, height: rect.bottom - rect.top })
    }

    #[napi]
    pub fn set_size(&self, handle: i64, width: i32, height: i32) -> Result<()> {
        if width < 0 || height < 0 {
            return Err(Error::from_reason("width e height nao podem ser negativos"));
        }

        apply_bounds(valid_hwnd(handle)?, None, Some((width, height)))
    }

    #[napi]
    pub fn get_window(&self, handle: Option<i64>) -> Result<Option<WindowInfo>> {
        let hwnd = match handle {
            Some(handle) => to_hwnd(handle),
            None => unsafe { GetForegroundWindow() },
        };

        if hwnd.is_null() || unsafe { IsWindow(hwnd) } == 0 {
            return Ok(None);
        }

        Ok(Some(build_info(hwnd)?))
    }

    #[napi]
    pub fn get_all_windows(&self, include_hidden: Option<bool>) -> Result<Vec<WindowInfo>> {
        let include_hidden = include_hidden.unwrap_or(false);
        let mut handles: Vec<HWND> = Vec::new();

        if unsafe { EnumWindows(Some(collect_window), &mut handles as *mut Vec<HWND> as LPARAM) } == 0 {
            return Err(win_error("EnumWindows"));
        }

        Ok(handles
            .into_iter()
            .filter(|&hwnd| include_hidden || is_listed(hwnd))
            .filter_map(|hwnd| build_info(hwnd).ok())
            .collect())
    }

    // "normal" | "maximized" | "minimized"
    #[napi]
    pub fn get_state(&self, handle: i64) -> Result<String> {
        Ok(state_of(valid_hwnd(handle)?).to_string())
    }

    #[napi]
    pub fn maximize(&self, handle: i64) -> Result<()> {
        unsafe { ShowWindow(valid_hwnd(handle)?, SW_MAXIMIZE) };

        Ok(())
    }

    #[napi]
    pub fn minimize(&self, handle: i64) -> Result<()> {
        unsafe { ShowWindow(valid_hwnd(handle)?, SW_MINIMIZE) };

        Ok(())
    }

    #[napi]
    pub fn restore(&self, handle: i64) -> Result<()> {
        unsafe { ShowWindow(valid_hwnd(handle)?, SW_RESTORE) };

        Ok(())
    }

    #[napi]
    pub fn close(&self, handle: i64) -> Result<()> {
        if unsafe { PostMessageW(valid_hwnd(handle)?, WM_CLOSE, 0, 0) } == 0 {
            return Err(win_error("PostMessageW"));
        }

        Ok(())
    }

    #[napi]
    pub fn focus(&self, handle: i64) -> Result<bool> {
        let hwnd = valid_hwnd(handle)?;

        unsafe {
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }

            let foreground = GetForegroundWindow();
            let current_thread = GetCurrentThreadId();
            let foreground_thread = if foreground.is_null() { 0 } else { GetWindowThreadProcessId(foreground, null_mut()) };

            let attached = foreground_thread != 0
                && foreground_thread != current_thread
                && AttachThreadInput(current_thread, foreground_thread, 1) != 0;

            BringWindowToTop(hwnd);

            let focused = SetForegroundWindow(hwnd) != 0;

            if attached {
                AttachThreadInput(current_thread, foreground_thread, 0);
            }

            Ok(focused)
        }
    }
}