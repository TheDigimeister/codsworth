#[cfg(windows)]
use windows::{
    Win32::Foundation::*,
    Win32::Graphics::Dwm::*,
    Win32::UI::WindowsAndMessaging::*,
    Win32::Graphics::Gdi::*,
    core::PCSTR,
};

#[cfg(windows)]
pub fn enable_window_transparency_by_title(title: &str) -> windows::core::Result<()> {
    unsafe {
        let title_cstr = std::ffi::CString::new(title).map_err(|_| windows::core::Error::from_win32())?;
        let hwnd = FindWindowA(PCSTR::null(), PCSTR(title_cstr.as_ptr() as *const u8));
        
        if hwnd.0 != 0 {
            enable_window_transparency(hwnd.0 as isize)
        } else {
            Ok(()) // Window not found yet, will try again later
        }
    }
}

#[cfg(windows)]
pub fn enable_window_transparency(window_handle: isize) -> windows::core::Result<()> {
    unsafe {
        let hwnd = HWND(window_handle);
        
        // Enable DWM composition
        let composition_enabled = DwmIsCompositionEnabled()?;
        
        if composition_enabled.as_bool() {
            // Set window attributes for transparency
            let policy = DWM_BLURBEHIND {
                dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
                fEnable: BOOL(1),
                hRgnBlur: HRGN::default(),
                fTransitionOnMaximized: BOOL(0),
            };
            
            DwmEnableBlurBehindWindow(hwnd, &policy)?;
            
            // Make the window layered for additional transparency control
            let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
            SetWindowLongW(hwnd, GWL_EXSTYLE, ex_style | WS_EX_LAYERED.0 as i32);
            
            // Set transparency (255 = opaque, 0 = fully transparent, 200 = semi-transparent)
            SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA)?;
            
            log::info!("Windows transparency enabled successfully");
        } else {
            log::warn!("DWM composition is not enabled");
        }
    }
    
    Ok(())
}

#[cfg(not(windows))]
pub fn enable_window_transparency(_window_handle: isize) -> Result<(), &'static str> {
    log::warn!("Window transparency is only supported on Windows");
    Ok(())
}
