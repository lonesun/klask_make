/// Initialize **winit backend** for Linux.
/// 
/// Since winit uses old wayland, this forces X11 on Linux. It should be called early,
/// **before creating any windows**.
pub fn initialize_winit_backend() {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WINIT_UNIX_BACKEND").is_none() {
        // SAFETY: Called at the start of main before any threads are spawned.
        unsafe { std::env::set_var("WINIT_UNIX_BACKEND", "x11") };
    }
}
