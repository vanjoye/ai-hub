use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use core::ffi::c_void;
use std::collections::HashSet;

const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x01;
const GW_OWNER: u32 = 4;
const SW_RESTORE: i32 = 9;
const SW_SHOW: i32 = 5;
const SWP_SHOWWINDOW: u32 = 0x0040;
const WM_CLOSE: u32 = 0x0010;
const SPI_GETWORKAREA: u32 = 0x0030;

#[repr(C)]
struct DataBlob {
    cb_data: u32,
    pb_data: *mut u8,
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

type WndEnumProc = Option<unsafe extern "system" fn(hwnd: isize, lparam: isize) -> i32>;

#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        p_data_in: *const DataBlob,
        sz_data_descr: *const u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut c_void,
        p_prompt_struct: *mut c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;

    fn CryptUnprotectData(
        p_data_in: *const DataBlob,
        ppsz_data_descr: *mut *mut u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut c_void,
        p_prompt_struct: *mut c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
    fn GetLastError() -> u32;
    fn GetCurrentThreadId() -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn EnumWindows(lp_enum_func: WndEnumProc, l_param: isize) -> i32;
    fn EnumChildWindows(hwnd_parent: isize, lp_enum_func: WndEnumProc, l_param: isize) -> i32;
    fn GetWindowThreadProcessId(hwnd: isize, lpdw_process_id: *mut u32) -> u32;
    fn IsWindowVisible(hwnd: isize) -> i32;
    fn IsIconic(hwnd: isize) -> i32;
    fn GetWindow(hwnd: isize, u_cmd: u32) -> isize;
    fn GetClassNameW(hwnd: isize, lp_class_name: *mut u16, n_max_count: i32) -> i32;
    fn GetWindowTextLengthW(hwnd: isize) -> i32;
    fn ShowWindow(hwnd: isize, n_cmd_show: i32) -> i32;
    fn BringWindowToTop(hwnd: isize) -> i32;
    fn GetForegroundWindow() -> isize;
    fn AttachThreadInput(id_attach: u32, id_attach_to: u32, f_attach: i32) -> i32;
    fn SetWindowPos(
        hwnd: isize,
        hwnd_insert_after: isize,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        u_flags: u32,
    ) -> i32;
    fn SetForegroundWindow(hwnd: isize) -> i32;
    fn PostMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> i32;
    fn SystemParametersInfoW(
        ui_action: u32,
        ui_param: u32,
        pv_param: *mut c_void,
        f_win_ini: u32,
    ) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> isize;
}

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: isize,
    h_instance: isize,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: isize,
    lp_template_name: *const u16,
    pv_reserved: *mut c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
}

/// Encrypt sensitive strings (e.g. proxy password) via Windows current-user DPAPI.
pub fn dpapi_encrypt(plaintext: &str) -> Result<String, String> {
    if plaintext.is_empty() {
        return Ok(String::new());
    }
    let bytes = plaintext.as_bytes();
    let in_blob = DataBlob {
        cb_data: bytes.len() as u32,
        pb_data: bytes.as_ptr() as *mut u8,
    };
    let mut out_blob = DataBlob {
        cb_data: 0,
        pb_data: std::ptr::null_mut(),
    };

    unsafe {
        let ok = CryptProtectData(
            &in_blob,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        );
        if ok == 0 || out_blob.pb_data.is_null() {
            return Err(format!("Windows DPAPI 加密失败 (Code {})", GetLastError()));
        }
        let slice = std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize);
        let encoded = B64.encode(slice);
        LocalFree(out_blob.pb_data as *mut c_void);
        Ok(format!("dpapi:{}", encoded))
    }
}

/// Decrypt DPAPI-protected string.
pub fn dpapi_decrypt(stored: &str) -> Result<String, String> {
    if stored.is_empty() {
        return Ok(String::new());
    }
    let Some(b64_part) = stored.strip_prefix("dpapi:") else {
        return Ok(stored.to_string());
    };
    let mut raw = B64
        .decode(b64_part)
        .map_err(|e| format!("DPAPI Base64 解码错误: {}", e))?;
    let in_blob = DataBlob {
        cb_data: raw.len() as u32,
        pb_data: raw.as_mut_ptr(),
    };
    let mut out_blob = DataBlob {
        cb_data: 0,
        pb_data: std::ptr::null_mut(),
    };

    unsafe {
        let ok = CryptUnprotectData(
            &in_blob,
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out_blob,
        );
        if ok == 0 || out_blob.pb_data.is_null() {
            return Err(format!("Windows DPAPI 解密失败 (Code {})", GetLastError()));
        }
        let slice = std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize);
        let text = String::from_utf8_lossy(slice).into_owned();
        LocalFree(out_blob.pb_data as *mut c_void);
        Ok(text)
    }
}

struct EnumContext {
    target_pids: HashSet<u32>,
    ordered_pids: Vec<u32>,
    found: Vec<(u32, isize)>,
}

unsafe extern "system" fn enum_chromium_windows_cb(hwnd: isize, lparam: isize) -> i32 {
    let ctx = &mut *(lparam as *mut EnumContext);
    if IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    if GetWindow(hwnd, GW_OWNER) != 0 {
        return 1;
    }
    if GetWindowTextLengthW(hwnd) <= 0 {
        return 1;
    }

    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if !ctx.target_pids.contains(&pid) {
        return 1;
    }

    let mut class_buf = [0u16; 64];
    let len = GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
    if len > 0 {
        let class_name = String::from_utf16_lossy(&class_buf[..len as usize]);
        if class_name == "Chrome_WidgetWin_1" {
            ctx.found.push((pid, hwnd));
        }
    }
    1
}

pub fn find_browser_windows_for_pids(pids: &[u32]) -> Vec<(u32, isize)> {
    if pids.is_empty() {
        return Vec::new();
    }
    let mut ctx = EnumContext {
        target_pids: pids.iter().copied().collect(),
        ordered_pids: pids.to_vec(),
        found: Vec::new(),
    };
    unsafe {
        EnumWindows(
            Some(enum_chromium_windows_cb),
            (&mut ctx as *mut EnumContext) as isize,
        );
    }

    let mut ordered = Vec::new();
    let mut seen_hwnd = HashSet::new();
    for pid in &ctx.ordered_pids {
        for (f_pid, hwnd) in &ctx.found {
            if f_pid == pid && seen_hwnd.insert(*hwnd) {
                ordered.push((*pid, *hwnd));
            }
        }
    }
    ordered
}

/// Reliably restore and bring an existing isolated browser window to the foreground on Windows 10/11.
pub fn activate_browser_window_for_pids(pids: &[u32]) -> bool {
    let wins = find_browser_windows_for_pids(pids);
    let Some((_, hwnd)) = wins.first().copied() else {
        return false;
    };
    bring_hwnd_to_foreground(hwnd);
    true
}

fn bring_hwnd_to_foreground(hwnd: isize) {
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        } else {
            ShowWindow(hwnd, SW_SHOW);
        }

        let fg = GetForegroundWindow();
        let cur_tid = GetCurrentThreadId();
        let mut fg_pid: u32 = 0;
        let fg_tid = if fg != 0 {
            GetWindowThreadProcessId(fg, &mut fg_pid)
        } else {
            0
        };

        if fg_tid != 0 && fg_tid != cur_tid {
            AttachThreadInput(cur_tid, fg_tid, 1);
            BringWindowToTop(hwnd);
            SetForegroundWindow(hwnd);
            AttachThreadInput(cur_tid, fg_tid, 0);
        } else {
            BringWindowToTop(hwnd);
            SetForegroundWindow(hwnd);
        }
    }
}

struct ChildMatchCtx {
    target_pids: HashSet<u32>,
    matched_pid: Option<u32>,
}

unsafe extern "system" fn enum_child_pid_cb(hwnd: isize, lparam: isize) -> i32 {
    let ctx = &mut *(lparam as *mut ChildMatchCtx);
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if ctx.target_pids.contains(&pid) {
        ctx.matched_pid = Some(pid);
        return 0;
    }
    1
}

unsafe extern "system" fn enum_any_app_windows_cb(hwnd: isize, lparam: isize) -> i32 {
    let ctx = &mut *(lparam as *mut EnumContext);
    if IsWindowVisible(hwnd) == 0 {
        return 1;
    }
    if GetWindow(hwnd, GW_OWNER) != 0 {
        return 1;
    }
    if GetWindowTextLengthW(hwnd) <= 0 {
        return 1;
    }

    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if ctx.target_pids.contains(&pid) {
        ctx.found.push((pid, hwnd));
        return 1;
    }

    // Handle Store/UWP apps hosted inside ApplicationFrameWindow
    let mut class_buf = [0u16; 64];
    let len = GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
    if len > 0 {
        let class_name = String::from_utf16_lossy(&class_buf[..len as usize]);
        if class_name == "ApplicationFrameWindow" {
            let mut child_ctx = ChildMatchCtx {
                target_pids: ctx.target_pids.clone(),
                matched_pid: None,
            };
            EnumChildWindows(
                hwnd,
                Some(enum_child_pid_cb),
                (&mut child_ctx as *mut ChildMatchCtx) as isize,
            );
            if let Some(m_pid) = child_ctx.matched_pid {
                ctx.found.push((m_pid, hwnd));
            }
        }
    }
    1
}

/// Find visible top-level windows for ANY desktop application PIDs (Electron, WinUI, Qt, UWP, etc.),
/// restore if minimized, and bring to foreground.
pub fn activate_any_window_for_pids(pids: &[u32]) -> bool {
    if pids.is_empty() {
        return false;
    }
    let mut ctx = EnumContext {
        target_pids: pids.iter().copied().collect(),
        ordered_pids: pids.to_vec(),
        found: Vec::new(),
    };
    unsafe {
        EnumWindows(
            Some(enum_any_app_windows_cb),
            (&mut ctx as *mut EnumContext) as isize,
        );
    }
    if let Some((_, hwnd)) = ctx.found.first().copied() {
        bring_hwnd_to_foreground(hwnd);
        true
    } else {
        false
    }
}

/// Open a validated HTTP/HTTPS URL in the Windows default browser via ShellExecuteW (no shell command string).
pub fn open_url_in_default_browser(url: &str) -> Result<(), String> {
    let op_w: Vec<u16> = "open\0".encode_utf16().collect();
    let url_w: Vec<u16> = format!("{}\0", url).encode_utf16().collect();
    let res = unsafe {
        ShellExecuteW(
            0,
            op_w.as_ptr(),
            url_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOW,
        )
    };
    if res <= 32 {
        return Err(format!("调用 Windows 默认浏览器失败 (错误码 {})", res));
    }
    Ok(())
}

/// Open native Windows file picker filtered to `.exe` applications.
pub fn pick_exe_file_dialog(title: &str) -> Result<Option<String>, String> {
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

    let mut file_buf = vec![0u16; 1024];
    let filter_w: Vec<u16> = "Windows 应用程序 (*.exe)\0*.exe\0\0"
        .encode_utf16()
        .collect();
    let title_w: Vec<u16> = format!("{}\0", title).encode_utf16().collect();

    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: 0,
        h_instance: 0,
        lpstr_filter: filter_w.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title_w.as_ptr(),
        flags: OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: std::ptr::null(),
        l_cust_data: 0,
        lpfn_hook: 0,
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };

    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok == 0 {
        return Ok(None);
    }
    let nul_pos = file_buf
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(file_buf.len());
    let path = String::from_utf16_lossy(&file_buf[..nul_pos]);
    if path.trim().is_empty() {
        Ok(None)
    } else {
        Ok(Some(path))
    }
}

/// Gracefully close ONLY windows belonging to a specific isolated browser PID via WM_CLOSE.
pub fn graceful_close_pid_windows(pid: u32) -> usize {
    let wins = find_browser_windows_for_pids(&[pid]);
    let count = wins.len();
    unsafe {
        for (_, hwnd) in wins {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
    }
    count
}

pub fn get_desktop_work_area() -> Rect {
    let mut rect = Rect {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };
    unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            (&mut rect as *mut Rect) as *mut c_void,
            0,
        );
    }
    rect
}

pub fn tile_windows_by_pids(pids: &[u32], layout: &str) -> Result<usize, String> {
    let wins = find_browser_windows_for_pids(pids);
    if wins.is_empty() {
        return Err("未找到已打开的对应 AI 浏览器窗口，请先打开账号".to_string());
    }

    let area = get_desktop_work_area();
    let total_w = (area.right - area.left).max(800);
    let total_h = (area.bottom - area.top).max(600);
    let n = wins.len() as i32;

    let (cols, rows) = if layout == "grid" && n >= 4 {
        let c = (n as f64).sqrt().ceil() as i32;
        let r = (n + c - 1) / c;
        (c, r)
    } else {
        (n, 1)
    };

    let cell_w = total_w / cols;
    let cell_h = total_h / rows;

    unsafe {
        for (idx, (_, hwnd)) in wins.iter().enumerate() {
            let i = idx as i32;
            let col = i % cols;
            let row = i / cols;
            let x = area.left + col * cell_w;
            let y = area.top + row * cell_h;
            let w = if col == cols - 1 { area.right - x } else { cell_w };
            let h = if row == rows - 1 { area.bottom - y } else { cell_h };

            if IsIconic(*hwnd) != 0 {
                ShowWindow(*hwnd, SW_RESTORE);
            }
            SetWindowPos(*hwnd, 0, x, y, w, h, SWP_SHOWWINDOW);
            SetForegroundWindow(*hwnd);
        }
    }

    Ok(wins.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dpapi_roundtrip_and_empty() {
        assert_eq!(dpapi_encrypt("").unwrap(), "");
        assert_eq!(dpapi_decrypt("").unwrap(), "");
        let secret = "My_Proxy_Secret_2026!@#";
        let encrypted = dpapi_encrypt(secret).expect("DPAPI encrypt");
        assert!(encrypted.starts_with("dpapi:"));
        assert!(!encrypted.contains(secret));
        let decrypted = dpapi_decrypt(&encrypted).expect("DPAPI decrypt");
        assert_eq!(decrypted, secret);
    }
}
