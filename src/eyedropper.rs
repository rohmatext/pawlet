use crate::color_engine::RgbColor;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct EyedropperSample {
    pub color: RgbColor,
    pub x: i32,
    pub y: i32,
    /// Monitor bounds (left, top, right, bottom) in physical pixels for smart loupe flipping.
    pub monitor_bounds: (i32, i32, i32, i32),
    /// 11x11 grid of pixels around the cursor for the floating magnifier loupe.
    pub grid: [[RgbColor; 11]; 11],
}

/// Minimum time after starting before a click is accepted as a pick.
const ARM_DELAY: Duration = Duration::from_millis(250);

/// Hook is installed and the session is running.
static HOOK_ACTIVE: AtomicBool = AtomicBool::new(false);
/// Clicks are accepted as picks only once armed (button released + delay elapsed).
static HOOK_ARMED: AtomicBool = AtomicBool::new(false);
/// Set by the hook on the button-down that should pick a color.
static PICK_REQUESTED: AtomicBool = AtomicBool::new(false);
/// Swallow the matching button-up of a swallowed button-down.
static SWALLOW_NEXT_UP: AtomicBool = AtomicBool::new(false);
/// Exact screen position (physical px) reported by the hook for the pick click.
static PICK_X: AtomicI32 = AtomicI32::new(0);
static PICK_Y: AtomicI32 = AtomicI32::new(0);
static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);
/// Context used by the hook to wake the UI so the loupe follows the cursor even outside the window.
static REPAINT_CTX: Mutex<Option<egui::Context>> = Mutex::new(None);

fn wake_ui() {
    if let Ok(guard) = REPAINT_CTX.try_lock() {
        if let Some(ctx) = guard.as_ref() {
            ctx.request_repaint();
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn low_level_mouse_proc(
    n_code: i32,
    w_param: windows_sys::Win32::Foundation::WPARAM,
    l_param: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, MSLLHOOKSTRUCT, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    };

    if n_code >= 0 && HOOK_ACTIVE.load(Ordering::Acquire) {
        let msg = w_param as u32;
        if msg == WM_MOUSEMOVE {
            wake_ui();
        } else if msg == WM_LBUTTONDOWN && HOOK_ARMED.load(Ordering::Acquire) {
            let info = &*(l_param as *const MSLLHOOKSTRUCT);
            PICK_X.store(info.pt.x, Ordering::Release);
            PICK_Y.store(info.pt.y, Ordering::Release);
            // Disarm immediately so a fast double-click can never produce a second pick.
            HOOK_ARMED.store(false, Ordering::Release);
            SWALLOW_NEXT_UP.store(true, Ordering::Release);
            PICK_REQUESTED.store(true, Ordering::Release);
            wake_ui();
            return 1; // Swallow click so desktop icons / other apps (and our own UI) do not react
        }
    }
    if n_code >= 0
        && w_param as u32 == WM_LBUTTONUP
        && SWALLOW_NEXT_UP.swap(false, Ordering::AcqRel)
    {
        return 1; // Swallow matching button-up
    }
    CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param)
}

#[cfg(windows)]
fn start_mouse_hook() {
    HOOK_ARMED.store(false, Ordering::Release);
    PICK_REQUESTED.store(false, Ordering::Release);
    SWALLOW_NEXT_UP.store(false, Ordering::Release);
    if HOOK_ACTIVE.swap(true, Ordering::AcqRel) {
        return;
    }

    std::thread::spawn(|| {
        use windows_sys::Win32::System::Threading::GetCurrentThreadId;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetMessageW, PeekMessageW, SetWindowsHookExW, UnhookWindowsHookEx, MSG, PM_NOREMOVE,
            WH_MOUSE_LL,
        };

        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            // Force creation of this thread's message queue before publishing its id,
            // so a WM_QUIT posted by stop_mouse_hook can never be lost.
            PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
            let my_tid = GetCurrentThreadId();
            HOOK_THREAD_ID.store(my_tid, Ordering::Release);

            // Session may have been cancelled while this thread was starting.
            if HOOK_ACTIVE.load(Ordering::Acquire) {
                let hook = SetWindowsHookExW(
                    WH_MOUSE_LL,
                    Some(low_level_mouse_proc),
                    std::ptr::null_mut(),
                    0,
                );
                if !hook.is_null() {
                    while HOOK_ACTIVE.load(Ordering::Acquire)
                        && GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0
                    {}
                    UnhookWindowsHookEx(hook);
                }
            }
            let _ = HOOK_THREAD_ID.compare_exchange(my_tid, 0, Ordering::AcqRel, Ordering::Acquire);
        }
    });
}

#[cfg(windows)]
fn stop_mouse_hook() {
    HOOK_ARMED.store(false, Ordering::Release);
    HOOK_ACTIVE.store(false, Ordering::Release);
    PICK_REQUESTED.store(false, Ordering::Release);
    let tid = HOOK_THREAD_ID.load(Ordering::Acquire);
    if tid != 0 {
        use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
        unsafe {
            PostThreadMessageW(tid, WM_QUIT, 0, 0);
        }
    }
}

#[cfg(windows)]
struct CachedGdiCapture {
    screen_dc: windows_sys::Win32::Graphics::Gdi::HDC,
    mem_dc: windows_sys::Win32::Graphics::Gdi::HDC,
    bmp: windows_sys::Win32::Graphics::Gdi::HBITMAP,
    old_obj: windows_sys::Win32::Graphics::Gdi::HGDIOBJ,
}

#[cfg(windows)]
impl Drop for CachedGdiCapture {
    fn drop(&mut self) {
        use windows_sys::Win32::Graphics::Gdi::{DeleteDC, DeleteObject, ReleaseDC, SelectObject};
        unsafe {
            if !self.mem_dc.is_null() {
                if !self.old_obj.is_null() {
                    SelectObject(self.mem_dc, self.old_obj);
                }
                if !self.bmp.is_null() {
                    DeleteObject(self.bmp);
                }
                DeleteDC(self.mem_dc);
            }
            if !self.screen_dc.is_null() {
                ReleaseDC(std::ptr::null_mut(), self.screen_dc);
            }
        }
    }
}

#[derive(Default)]
pub struct EyedropperState {
    pub active: bool,
    pub add_to_palette: bool,
    pub last_sample: Option<EyedropperSample>,
    started_at: Option<Instant>,
    cancel_rect_px: Option<(i32, i32, i32, i32)>,
    #[cfg(windows)]
    gdi_cache: Option<CachedGdiCapture>,
}

impl Drop for EyedropperState {
    fn drop(&mut self) {
        #[cfg(windows)]
        stop_mouse_hook();
    }
}

impl EyedropperState {
    pub fn start(&mut self, add_to_palette: bool, ctx: &egui::Context) {
        self.active = true;
        self.add_to_palette = add_to_palette;
        self.last_sample = None;
        self.started_at = Some(Instant::now());
        self.cancel_rect_px = None;
        if let Ok(mut guard) = REPAINT_CTX.lock() {
            *guard = Some(ctx.clone());
        }
        #[cfg(windows)]
        {
            self.ensure_gdi_cache();
            start_mouse_hook();
            // Sample immediately so the loupe can appear on the very next frame.
            self.sample_under_cursor();
        }
        ctx.request_repaint();
    }

    /// Screen rect (physical px) of our own "cancel" button; a click there cancels instead of picking.
    pub fn set_cancel_rect_px(&mut self, rect: Option<(i32, i32, i32, i32)>) {
        self.cancel_rect_px = rect;
    }

    pub fn cancel(&mut self) {
        self.active = false;
        self.started_at = None;
        self.cancel_rect_px = None;
        #[cfg(windows)]
        {
            stop_mouse_hook();
            self.gdi_cache = None;
        }
    }

    #[cfg(windows)]
    fn ensure_gdi_cache(&mut self) {
        if self.gdi_cache.is_some() {
            return;
        }
        use windows_sys::Win32::Graphics::Gdi::{
            CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, ReleaseDC,
            SelectObject,
        };
        unsafe {
            let screen_dc = GetDC(std::ptr::null_mut());
            if screen_dc.is_null() {
                return;
            }
            let mem_dc = CreateCompatibleDC(screen_dc);
            let bmp = CreateCompatibleBitmap(screen_dc, 11, 11);
            if !mem_dc.is_null() && !bmp.is_null() {
                let old_obj = SelectObject(mem_dc, bmp);
                self.gdi_cache = Some(CachedGdiCapture {
                    screen_dc,
                    mem_dc,
                    bmp,
                    old_obj,
                });
            } else {
                if !bmp.is_null() {
                    DeleteObject(bmp);
                }
                if !mem_dc.is_null() {
                    DeleteDC(mem_dc);
                }
                ReleaseDC(std::ptr::null_mut(), screen_dc);
            }
        }
    }

    #[cfg(windows)]
    fn sample_under_cursor(&mut self) {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
        let mut pt = POINT { x: 0, y: 0 };
        if unsafe { GetCursorPos(&mut pt) } != 0 {
            if let Some(s) = self.sample_at(pt.x, pt.y) {
                self.last_sample = Some(s);
            }
        }
    }

    /// Captures an 11x11 pixel grid centered at (x, y) in physical screen px.
    #[cfg(windows)]
    fn sample_at(&mut self, x: i32, y: i32) -> Option<EyedropperSample> {
        use windows_sys::Win32::Foundation::{POINT, RECT};
        use windows_sys::Win32::Graphics::Gdi::{
            BitBlt, GetDIBits, GetMonitorInfoW, MonitorFromPoint, BITMAPINFO, BITMAPINFOHEADER,
            BI_RGB, DIB_RGB_COLORS, MONITORINFO, MONITOR_DEFAULTTONEAREST, SRCCOPY,
        };

        self.ensure_gdi_cache();
        let cache = self.gdi_cache.as_ref()?;
        unsafe {
            if BitBlt(cache.mem_dc, 0, 0, 11, 11, cache.screen_dc, x - 5, y - 5, SRCCOPY) == 0 {
                return None;
            }

            let mut bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: 11,
                    biHeight: -11,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [std::mem::zeroed()],
            };

            let mut buf = [0u8; 11 * 11 * 4];
            if GetDIBits(
                cache.mem_dc,
                cache.bmp,
                0,
                11,
                buf.as_mut_ptr() as *mut _,
                &mut bmi,
                DIB_RGB_COLORS,
            ) == 0
            {
                return None;
            }

            let mut grid = [[RgbColor::new(0, 0, 0); 11]; 11];
            for (gy, row) in grid.iter_mut().enumerate() {
                for (gx, cell) in row.iter_mut().enumerate() {
                    let idx = (gy * 11 + gx) * 4;
                    *cell = RgbColor::new(buf[idx + 2], buf[idx + 1], buf[idx]);
                }
            }

            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                rcMonitor: RECT { left: 0, top: 0, right: 1920, bottom: 1080 },
                rcWork: RECT { left: 0, top: 0, right: 1920, bottom: 1080 },
                dwFlags: 0,
            };
            let hmon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
            if !hmon.is_null() {
                GetMonitorInfoW(hmon, &mut mi);
            }

            Some(EyedropperSample {
                color: grid[5][5],
                x,
                y,
                monitor_bounds: (
                    mi.rcMonitor.left,
                    mi.rcMonitor.top,
                    mi.rcMonitor.right,
                    mi.rcMonitor.bottom,
                ),
                grid,
            })
        }
    }

    /// Updates the loupe sample and returns a color once the user clicks.
    /// The global WH_MOUSE_LL hook swallows the click so desktop icons/other apps are not triggered.
    pub fn poll(&mut self) -> Option<RgbColor> {
        if !self.active {
            return None;
        }

        #[cfg(windows)]
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
                GetAsyncKeyState, VK_ESCAPE, VK_LBUTTON,
            };

            unsafe {
                if (GetAsyncKeyState(VK_ESCAPE as i32) as u16 & 0x8000) != 0 {
                    self.cancel();
                    return None;
                }
            }

            // Handle a pending pick first, sampling the exact pixel the hook reported.
            if PICK_REQUESTED.swap(false, Ordering::AcqRel) {
                let x = PICK_X.load(Ordering::Acquire);
                let y = PICK_Y.load(Ordering::Acquire);
                let clicked_cancel = self
                    .cancel_rect_px
                    .is_some_and(|(l, t, r, b)| x >= l && x <= r && y >= t && y <= b);
                let picked = if clicked_cancel {
                    None
                } else {
                    self.sample_at(x, y)
                        .map(|s| s.color)
                        .or_else(|| self.last_sample.as_ref().map(|s| s.color))
                };
                self.cancel();
                return picked;
            }

            // Arm only after the click that started the session is fully released.
            if !HOOK_ARMED.load(Ordering::Acquire) {
                let elapsed_ok = self
                    .started_at
                    .map(|t| t.elapsed() >= ARM_DELAY)
                    .unwrap_or(true);
                let lbutton_up =
                    unsafe { (GetAsyncKeyState(VK_LBUTTON as i32) as u16 & 0x8000) == 0 };
                if elapsed_ok && lbutton_up {
                    HOOK_ARMED.store(true, Ordering::Release);
                }
            }

            self.sample_under_cursor();
        }

        None
    }
}
