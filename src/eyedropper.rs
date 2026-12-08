use crate::color_engine::RgbColor;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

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

static HOOK_ACTIVE: AtomicBool = AtomicBool::new(false);
static PICK_REQUESTED: AtomicBool = AtomicBool::new(false);
static SWALLOW_NEXT_UP: AtomicBool = AtomicBool::new(false);
static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);

#[cfg(windows)]
unsafe extern "system" fn low_level_mouse_proc(
    n_code: i32,
    w_param: windows_sys::Win32::Foundation::WPARAM,
    l_param: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, WM_LBUTTONDOWN, WM_LBUTTONUP,
    };

    if n_code >= 0 {
        let msg = w_param as u32;
        if msg == WM_LBUTTONDOWN && HOOK_ACTIVE.load(Ordering::Acquire) {
            PICK_REQUESTED.store(true, Ordering::Release);
            SWALLOW_NEXT_UP.store(true, Ordering::Release);
            return 1; // Swallow click so desktop icons / other apps do not open
        }
        if msg == WM_LBUTTONUP && SWALLOW_NEXT_UP.swap(false, Ordering::AcqRel) {
            return 1; // Swallow matching button-up
        }
    }
    CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param)
}

#[cfg(windows)]
fn start_mouse_hook() {
    if HOOK_ACTIVE.swap(true, Ordering::AcqRel) {
        return;
    }
    PICK_REQUESTED.store(false, Ordering::Release);
    SWALLOW_NEXT_UP.store(false, Ordering::Release);

    std::thread::spawn(|| {
        use windows_sys::Win32::System::Threading::GetCurrentThreadId;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetMessageW, SetWindowsHookExW, UnhookWindowsHookEx, MSG, WH_MOUSE_LL,
        };

        unsafe {
            HOOK_THREAD_ID.store(GetCurrentThreadId(), Ordering::Release);
            let hook = SetWindowsHookExW(
                WH_MOUSE_LL,
                Some(low_level_mouse_proc),
                std::ptr::null_mut(),
                0,
            );
            if !hook.is_null() {
                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
                UnhookWindowsHookEx(hook);
            }
            HOOK_THREAD_ID.store(0, Ordering::Release);
        }
    });
}

#[cfg(windows)]
fn stop_mouse_hook() {
    HOOK_ACTIVE.store(false, Ordering::Release);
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
        use windows_sys::Win32::Graphics::Gdi::{
            DeleteDC, DeleteObject, ReleaseDC, SelectObject,
        };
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
    last_x: i32,
    last_y: i32,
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
    pub fn start(&mut self, add_to_palette: bool) {
        self.active = true;
        self.add_to_palette = add_to_palette;
        self.last_x = i32::MIN;
        self.last_y = i32::MIN;
        #[cfg(windows)]
        {
            self.ensure_gdi_cache();
            start_mouse_hook();
        }
    }

    pub fn cancel(&mut self) {
        self.active = false;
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

    /// Polls screen pixel under cursor using a cached GDI DC/HBITMAP + single BitBlt.
    /// Global WH_MOUSE_LL swallows the click so desktop icons/other apps are not triggered.
    pub fn poll(&mut self) -> Option<RgbColor> {
        if !self.active {
            return None;
        }

        #[cfg(windows)]
        {
            use windows_sys::Win32::Foundation::{POINT, RECT};
            use windows_sys::Win32::Graphics::Gdi::{
                BitBlt, GetDIBits, GetMonitorInfoW, MonitorFromPoint, BITMAPINFO,
                BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, MONITORINFO, MONITOR_DEFAULTTONEAREST,
                SRCCOPY,
            };
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE};
            use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;

            unsafe {
                if (GetAsyncKeyState(VK_ESCAPE as i32) as u16 & 0x8000) != 0 {
                    self.cancel();
                    return None;
                }

                self.ensure_gdi_cache();

                let mut pt = POINT { x: 0, y: 0 };
                if GetCursorPos(&mut pt) != 0 && (pt.x != self.last_x || pt.y != self.last_y) {
                    self.last_x = pt.x;
                    self.last_y = pt.y;

                    if let Some(cache) = &self.gdi_cache {
                        BitBlt(
                            cache.mem_dc,
                            0,
                            0,
                            11,
                            11,
                            cache.screen_dc,
                            pt.x - 5,
                            pt.y - 5,
                            SRCCOPY,
                        );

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
                        GetDIBits(
                            cache.mem_dc,
                            cache.bmp,
                            0,
                            11,
                            buf.as_mut_ptr() as *mut _,
                            &mut bmi,
                            DIB_RGB_COLORS,
                        );

                        let mut grid = [[RgbColor::new(0, 0, 0); 11]; 11];
                        for y in 0..11 {
                            for x in 0..11 {
                                let idx = (y * 11 + x) * 4;
                                grid[y][x] =
                                    RgbColor::new(buf[idx + 2], buf[idx + 1], buf[idx]);
                            }
                        }
                        let mut mi = MONITORINFO {
                            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                            rcMonitor: RECT {
                                left: 0,
                                top: 0,
                                right: 1920,
                                bottom: 1080,
                            },
                            rcWork: RECT {
                                left: 0,
                                top: 0,
                                right: 1920,
                                bottom: 1080,
                            },
                            dwFlags: 0,
                        };
                        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
                        if !hmon.is_null() {
                            GetMonitorInfoW(hmon, &mut mi);
                        }
                        let center = grid[5][5];
                        self.last_sample = Some(EyedropperSample {
                            color: center,
                            x: pt.x,
                            y: pt.y,
                            monitor_bounds: (
                                mi.rcMonitor.left,
                                mi.rcMonitor.top,
                                mi.rcMonitor.right,
                                mi.rcMonitor.bottom,
                            ),
                            grid,
                        });
                    }
                }

                if PICK_REQUESTED.swap(false, Ordering::AcqRel) {
                    self.cancel();
                    return self.last_sample.as_ref().map(|s| s.color);
                }
            }
        }

        None
    }
}
