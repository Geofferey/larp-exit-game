//! Finding the title image among the process's loaded modules.

use core::ffi::c_void;
use core::mem;
use core::ptr;
use core::slice;

use crate::exit_game::{
    ENTER_AT, ENTER_PROLOGUE, SET_EXIT_GAME_VISIBLE, SHOW_CALL_SITE, SHOW_SETUP, SHOW_SETUP_AT,
    SLOT_AT,
};
use crate::patch::is_call_to;

type Handle = *mut c_void;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> Handle;
    fn K32EnumProcessModules(
        process: Handle,
        modules: *mut Handle,
        size: u32,
        needed: *mut u32,
    ) -> i32;
}

/// The base of the first loaded module that is the supported title build.
pub fn matching_title_image() -> Option<usize> {
    let mut modules = [ptr::null_mut(); 1024];
    let mut needed = 0u32;
    // SAFETY: the current process's pseudo handle and a local array.
    let listed = unsafe {
        K32EnumProcessModules(
            GetCurrentProcess(),
            modules.as_mut_ptr(),
            mem::size_of_val(&modules) as u32,
            &mut needed,
        )
    };
    if listed == 0 {
        return None;
    }
    let count = (needed as usize / mem::size_of::<Handle>()).min(modules.len());
    modules[..count]
        .iter()
        .map(|&module| module as usize)
        .find(|&base| matches_title(base))
}

/// True when `base` is the supported title image: a PE whose entries at the
/// hook sites are the expected code. This is name-agnostic, so it works
/// under any loader that maps the image as a module.
pub fn matches_title(base: usize) -> bool {
    if base == 0 {
        return false;
    }
    // SAFETY: base is a module handle from the loader, so its PE image is
    // mapped and readable; the header is checked before anything further.
    unsafe {
        let Some(image_size) = size_of_image(base) else {
            return false;
        };
        let needed = (SLOT_AT + mem::size_of::<usize>())
            .max(ENTER_AT + ENTER_PROLOGUE.len())
            .max(SHOW_SETUP_AT + SHOW_SETUP.len())
            .max(SHOW_CALL_SITE + 5);
        if image_size < needed {
            return false;
        }
        let enter = slice::from_raw_parts((base + ENTER_AT) as *const u8, ENTER_PROLOGUE.len());
        let setup = slice::from_raw_parts((base + SHOW_SETUP_AT) as *const u8, SHOW_SETUP.len());
        let call = slice::from_raw_parts((base + SHOW_CALL_SITE) as *const u8, 5);
        enter == &ENTER_PROLOGUE[..]
            && setup == &SHOW_SETUP[..]
            && is_call_to(call, base + SHOW_CALL_SITE, base + SET_EXIT_GAME_VISIBLE)
    }
}

/// The mapped size (`SizeOfImage`) of the PE at `base`, if it is one.
///
/// # Safety
/// `base` is a mapped PE image.
pub unsafe fn size_of_image(base: usize) -> Option<usize> {
    // SAFETY: the caller's mapped image; the header is checked first.
    unsafe {
        if base == 0 || ptr::read_unaligned(base as *const u16) != 0x5a4d {
            return None; // "MZ"
        }
        let nt = base + ptr::read_unaligned((base + 0x3c) as *const u32) as usize;
        if ptr::read_unaligned(nt as *const u32) != u32::from_le_bytes(*b"PE\0\0") {
            return None;
        }
        Some(ptr::read_unaligned((nt + 0x50) as *const u32) as usize)
    }
}
