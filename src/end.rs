//! Ending the title from a mod: the window's close path when the runner
//! handles it, and a direct termination when it does not.

use core::ffi::c_void;
use core::ptr;
use core::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

type Handle = *mut c_void;
type Hwnd = *mut c_void;

const WM_CLOSE: u32 = 0x0010;
const GWLP_WNDPROC: i32 = -4;
const GA_ROOTOWNER: u32 = 3;

#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> Handle;
    fn GetCurrentProcessId() -> u32;
    fn TerminateProcess(process: Handle, code: u32) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumWindows(
        callback: Option<unsafe extern "system" fn(Hwnd, isize) -> i32>,
        param: isize,
    ) -> i32;
    fn GetWindowThreadProcessId(window: Hwnd, process: *mut u32) -> u32;
    fn IsWindowVisible(window: Hwnd) -> i32;
    fn GetAncestor(window: Hwnd, flags: u32) -> Hwnd;
    fn GetWindowRect(window: Hwnd, rect: *mut Rect) -> i32;
    fn GetWindowLongPtrW(window: Hwnd, index: i32) -> isize;
    fn PostMessageW(window: Hwnd, message: u32, wparam: usize, lparam: isize) -> i32;
}

/// How long the window's close gets to end the process before it is ended
/// directly. The runner's own suspend deadline is a second.
const CLOSE_DEADLINE: Duration = Duration::from_secs(10);

/// The title image, so its window procedure can be told from the runner's.
static IMAGE: AtomicUsize = AtomicUsize::new(0);
static IMAGE_END: AtomicUsize = AtomicUsize::new(0);

/// Remembers the title image for [`title_owns_proc`].
pub fn remember_image(base: usize, size: usize) {
    IMAGE.store(base, Ordering::Release);
    IMAGE_END.store(base + size, Ordering::Release);
}

/// Ends the title. Closing its window is what the close button does: the
/// runner's window procedure suspends the title, drains saves and ends the
/// process. When there is no window, or the title's own procedure would just
/// destroy it under the swap chain, the process is ended directly; so it is
/// if the close has not ended it after [`CLOSE_DEADLINE`].
pub fn end_title() {
    let window = title_window();
    if window.is_null() || title_owns_proc(window) {
        terminate();
        return;
    }
    // SAFETY: a window of this process.
    unsafe { PostMessageW(window, WM_CLOSE, 0, 0) };
    thread::spawn(|| {
        thread::sleep(CLOSE_DEADLINE);
        terminate();
    });
}

fn terminate() {
    // SAFETY: ends this process, as the runner's own end path does (not
    // std::process::exit: its DLL teardown would run under the title's
    // threads).
    unsafe { TerminateProcess(GetCurrentProcess(), 0) };
}

/// The largest visible top-level window of this process without an owner:
/// the one the title shows its picture in.
fn title_window() -> Hwnd {
    unsafe extern "system" fn visit(window: Hwnd, param: isize) -> i32 {
        let mut process = 0u32;
        // SAFETY: a window from the enumeration; `param` is ours.
        unsafe {
            GetWindowThreadProcessId(window, &mut process);
            if process != GetCurrentProcessId()
                || IsWindowVisible(window) == 0
                || GetAncestor(window, GA_ROOTOWNER) != window
            {
                return 1;
            }
            let mut rect = Rect { left: 0, top: 0, right: 0, bottom: 0 };
            if GetWindowRect(window, &mut rect) == 0 {
                return 1;
            }
            let area = i64::from(rect.right - rect.left) * i64::from(rect.bottom - rect.top);
            let best = &mut *(param as *mut (Hwnd, i64));
            if area > best.1 {
                *best = (window, area);
            }
        }
        1
    }
    let mut best: (Hwnd, i64) = (ptr::null_mut(), -1);
    // SAFETY: the callback only writes `best`, which outlives the call.
    unsafe { EnumWindows(Some(visit), &mut best as *mut _ as isize) };
    best.0
}

/// Whether the window's procedure is the title's own (the runner has not
/// hooked it), in which case closing the window would destroy it under the
/// swap chain rather than end the title cleanly.
fn title_owns_proc(window: Hwnd) -> bool {
    let base = IMAGE.load(Ordering::Acquire);
    let end = IMAGE_END.load(Ordering::Acquire);
    // SAFETY: a window handle; the procedure is read, not called.
    let proc = unsafe { GetWindowLongPtrW(window, GWLP_WNDPROC) } as usize;
    base != 0 && proc >= base && proc < end
}
