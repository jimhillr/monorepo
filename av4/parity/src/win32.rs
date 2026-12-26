//! The Windows calls the suite makes, and the only `unsafe` code in the
//! workspace.
//!
//! Every function here is safe to call with any [`Handle`]: Windows
//! checks a handle itself and answers "no" for one that is stale or
//! made up, and every buffer handed over is owned here and outlives
//! the call. Nothing outside this file touches a raw pointer.

use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    BITMAPINFO, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDC, GetDIBits, ReleaseDC, SRCCOPY, SelectObject,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, IsWindowEnabled, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GetClassNameW, GetDlgCtrlID, GetMenu, GetMenuItemCount,
    GetMenuItemID, GetMenuState, GetMenuStringW, GetSubMenu, GetWindowRect,
    GetWindowThreadProcessId, HMENU, IsWindow, IsWindowVisible, PostMessageW, SendMessageTimeoutW,
    SetForegroundWindow,
};
use windows_sys::core::BOOL;

/// Asks a window for its text.
const WM_GETTEXT: u32 = 0x000D;
/// Asks a window to close, as its X button does.
pub const WM_CLOSE: u32 = 0x0010;
/// What a menu entry sends its window when chosen.
pub const WM_COMMAND: u32 = 0x0111;
/// Presses a button.
pub const BM_CLICK: u32 = 0x00F5;
/// The Alt key.
pub const VK_MENU: u16 = 0x12;
/// Give up on a window that is not answering.
const SMTO_ABORTIFHUNG: u32 = 0x0002;
/// Menu entries are named by where they sit, not by number.
const MF_BYPOSITION: u32 = 0x0400;
/// A menu entry that cannot be chosen.
const MF_GRAYED_OR_DISABLED: u32 = 0x0003;
/// The longest text read from one window, in UTF-16 units.
const LONGEST_TEXT: usize = 4096;
/// How long a window gets to answer, in milliseconds.
const ANSWER_WITHIN: u32 = 2000;
/// How deep a menu is followed.
const DEEPEST_MENU: usize = 4;
/// The largest picture taken, a side, in pixels.
const LARGEST_SIDE: i32 = 8192;

/// A window or a control on one. Only this file knows what is inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle(isize);

impl Handle {
    fn raw(self) -> HWND {
        self.0 as HWND
    }
}

/// One entry of a window's menus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    /// The captions from the menu bar down to the entry.
    pub path: Vec<String>,
    /// The number the entry sends when chosen.
    pub id: u32,
    /// Whether it is grayed out.
    pub grayed: bool,
}

#[allow(unsafe_code)]
mod raw {
    use super::*;

    unsafe extern "system" fn collect(window: HWND, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the address of the `Vec` that `windows` below
        // keeps alive for the whole of the call that runs this callback,
        // and nothing else touches it meanwhile.
        let list = unsafe { &mut *(list as *mut Vec<Handle>) };
        list.push(Handle(window as isize));
        1
    }

    /// Every top-level window, front first, or every control inside
    /// `parent`.
    pub fn windows(parent: Option<Handle>) -> Vec<Handle> {
        let mut list: Vec<Handle> = Vec::new();
        let address = &raw mut list as LPARAM;
        // SAFETY: `collect` matches the callback Windows asks for, and
        // `address` points at `list`, which lives until after the call.
        unsafe {
            match parent {
                Some(parent) => EnumChildWindows(parent.raw(), Some(collect), address),
                None => EnumWindows(Some(collect), address),
            };
        }
        list
    }

    pub fn process_of(window: Handle) -> u32 {
        let mut process = 0_u32;
        // SAFETY: `process` is a valid place for the one number written.
        unsafe { GetWindowThreadProcessId(window.raw(), &raw mut process) };
        process
    }

    pub fn class(window: Handle) -> String {
        let mut buffer = [0_u16; 256];
        // SAFETY: the buffer is 256 units long and Windows is told so.
        let length = unsafe { GetClassNameW(window.raw(), buffer.as_mut_ptr(), 256) };
        text_of(&buffer, length)
    }

    pub fn text(window: Handle) -> String {
        let mut buffer = vec![0_u16; LONGEST_TEXT];
        let mut length = 0_usize;
        // SAFETY: the buffer is `LONGEST_TEXT` units long and the window
        // is told so; `length` is a valid place for the answer. The call
        // gives up on a window that does not answer.
        unsafe {
            SendMessageTimeoutW(
                window.raw(),
                WM_GETTEXT,
                LONGEST_TEXT,
                buffer.as_mut_ptr() as LPARAM,
                SMTO_ABORTIFHUNG,
                ANSWER_WITHIN,
                &raw mut length,
            );
        }
        text_of(&buffer, i32::try_from(length).unwrap_or(0))
    }

    pub fn place(window: Handle) -> RECT {
        let mut place = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        // SAFETY: `place` is a valid place for the four numbers written.
        unsafe { GetWindowRect(window.raw(), &raw mut place) };
        place
    }

    pub fn flag(window: Handle, ask: unsafe extern "system" fn(HWND) -> BOOL) -> bool {
        // SAFETY: each function passed here only reads the state of a
        // window and takes any handle.
        unsafe { ask(window.raw()) != 0 }
    }

    pub fn id(window: Handle) -> i32 {
        // SAFETY: reads one number of a window; takes any handle.
        unsafe { GetDlgCtrlID(window.raw()) }
    }

    pub fn post(window: Handle, message: u32, first: usize, second: isize) -> bool {
        // SAFETY: the message is queued with two plain numbers; no
        // pointer is handed over.
        unsafe { PostMessageW(window.raw(), message, first, second) != 0 }
    }

    pub fn to_front(window: Handle) {
        // SAFETY: takes any handle; Windows may refuse, which is fine.
        unsafe { SetForegroundWindow(window.raw()) };
    }

    pub fn menu_bar(window: Handle) -> HMENU {
        // SAFETY: reads a window's menu handle; takes any handle.
        unsafe { GetMenu(window.raw()) }
    }

    /// The entries of one menu: caption, the number it sends, whether
    /// it is grayed, and the menu it opens if it opens one.
    pub fn entries(menu: HMENU) -> Vec<(String, u32, bool, HMENU)> {
        // SAFETY: reads a count; a stale menu handle answers -1.
        let count = unsafe { GetMenuItemCount(menu) }.clamp(0, 200);
        let mut list = Vec::new();
        for at in 0..count {
            let mut buffer = [0_u16; 256];
            let position = u32::try_from(at).unwrap_or(0);
            // SAFETY: the buffer is 256 units long and Windows is told
            // so; the other calls read plain numbers and handles.
            let (length, id, state, below) = unsafe {
                (
                    GetMenuStringW(menu, position, buffer.as_mut_ptr(), 256, MF_BYPOSITION),
                    GetMenuItemID(menu, at),
                    GetMenuState(menu, position, MF_BYPOSITION),
                    GetSubMenu(menu, at),
                )
            };
            let grayed = state != u32::MAX && state & MF_GRAYED_OR_DISABLED != 0;
            list.push((text_of(&buffer, length), id, grayed, below));
        }
        list
    }

    pub fn key(key: u16, down: bool) {
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: key,
                    wScan: 0,
                    dwFlags: if down { 0 } else { KEYEVENTF_KEYUP },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        };
        let size = i32::try_from(size_of::<INPUT>()).unwrap_or(0);
        // SAFETY: one fully written `INPUT` is handed over with its size.
        unsafe { SendInput(1, &raw const input, size) };
    }

    /// The pixels of a rectangle of the screen as rows of red, green
    /// and blue bytes, top row first.
    pub fn pixels(place: RECT) -> Option<(u32, u32, Vec<u8>)> {
        let (width, height) = (place.right - place.left, place.bottom - place.top);
        if !(1..=LARGEST_SIDE).contains(&width) || !(1..=LARGEST_SIDE).contains(&height) {
            return None;
        }
        let (wide, high) = (usize::try_from(width).ok()?, usize::try_from(height).ok()?);
        let mut bytes = vec![0_u8; wide * high * 4];
        // SAFETY: each handle made here is checked before use and freed
        // before returning. `bytes` holds exactly width x height 32-bit
        // pixels, which is what the header asks `GetDIBits` to write.
        let lines = unsafe {
            let screen = GetDC(core::ptr::null_mut());
            if screen.is_null() {
                return None;
            }
            let memory = CreateCompatibleDC(screen);
            let bitmap = CreateCompatibleBitmap(screen, width, height);
            let mut lines = 0;
            if !memory.is_null() && !bitmap.is_null() {
                let before = SelectObject(memory, bitmap);
                BitBlt(
                    memory, 0, 0, width, height, screen, place.left, place.top, SRCCOPY,
                );
                SelectObject(memory, before);
                let mut header: BITMAPINFO = core::mem::zeroed();
                header.bmiHeader.biSize = 40;
                header.bmiHeader.biWidth = width;
                // A negative height asks for the top row first.
                header.bmiHeader.biHeight = -height;
                header.bmiHeader.biPlanes = 1;
                header.bmiHeader.biBitCount = 32;
                lines = GetDIBits(
                    memory,
                    bitmap,
                    0,
                    u32::try_from(height).unwrap_or(0),
                    bytes.as_mut_ptr().cast(),
                    &raw mut header,
                    DIB_RGB_COLORS,
                );
            }
            if !bitmap.is_null() {
                DeleteObject(bitmap);
            }
            if !memory.is_null() {
                DeleteDC(memory);
            }
            ReleaseDC(core::ptr::null_mut(), screen);
            lines
        };
        if lines != height {
            return None;
        }
        // Windows hands back blue, green, red and a spare byte.
        let colors = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|pixel| [pixel[2], pixel[1], pixel[0]])
            .collect();
        Some((
            u32::try_from(width).ok()?,
            u32::try_from(height).ok()?,
            colors,
        ))
    }

    fn text_of(buffer: &[u16], length: i32) -> String {
        let length = usize::try_from(length).unwrap_or(0).min(buffer.len());
        String::from_utf16_lossy(buffer.get(..length).unwrap_or(&[]))
    }

    pub const VISIBLE: unsafe extern "system" fn(HWND) -> BOOL = IsWindowVisible;
    pub const ENABLED: unsafe extern "system" fn(HWND) -> BOOL = IsWindowEnabled;
    pub const ALIVE: unsafe extern "system" fn(HWND) -> BOOL = IsWindow;
}

/// The visible top-level windows of a process, front first.
#[must_use]
pub fn top_windows(process: u32) -> Vec<Handle> {
    raw::windows(None)
        .into_iter()
        .filter(|&window| raw::process_of(window) == process && visible(window))
        .collect()
}

/// Every control inside a window, at any depth.
#[must_use]
pub fn children(window: Handle) -> Vec<Handle> {
    raw::windows(Some(window))
}

/// The kind of window, as Windows names it.
#[must_use]
pub fn class(window: Handle) -> String {
    raw::class(window)
}

/// A window's title, or a control's caption or contents.
#[must_use]
pub fn text(window: Handle) -> String {
    raw::text(window)
}

/// Where a window is on the screen: left, top, width, height.
#[must_use]
pub fn place(window: Handle) -> (i32, i32, i32, i32) {
    let place = raw::place(window);
    (
        place.left,
        place.top,
        place.right - place.left,
        place.bottom - place.top,
    )
}

/// Whether a window is shown.
#[must_use]
pub fn visible(window: Handle) -> bool {
    raw::flag(window, raw::VISIBLE)
}

/// Whether a window can be used.
#[must_use]
pub fn enabled(window: Handle) -> bool {
    raw::flag(window, raw::ENABLED)
}

/// Whether a window still exists.
#[must_use]
pub fn alive(window: Handle) -> bool {
    raw::flag(window, raw::ALIVE)
}

/// The number a form gave a control.
#[must_use]
pub fn id(window: Handle) -> i32 {
    raw::id(window)
}

/// Queues a message for a window. False when Windows refused it.
pub fn post(window: Handle, message: u32, first: usize) -> bool {
    raw::post(window, message, first, 0)
}

/// Brings a window to the front, if Windows allows.
pub fn to_front(window: Handle) {
    raw::to_front(window);
}

/// Every entry of a window's menus that sends a number when chosen.
#[must_use]
pub fn menu_entries(window: Handle) -> Vec<MenuEntry> {
    let mut found = Vec::new();
    // Menus still to read, each with the captions that lead to it.
    let mut waiting = vec![(raw::menu_bar(window), Vec::<String>::new())];
    while let Some((menu, path)) = waiting.pop() {
        if menu.is_null() {
            continue;
        }
        for (caption, id, grayed, below) in raw::entries(menu) {
            let mut path = path.clone();
            // A shortcut key follows a tab; it is not part of the caption.
            path.push(caption.split('\t').next().unwrap_or("").to_owned());
            if below.is_null() {
                found.push(MenuEntry { path, id, grayed });
            } else if path.len() < DEEPEST_MENU {
                waiting.push((below, path));
            }
        }
    }
    found
}

/// Presses or lets go of a key, for whichever window is in front.
pub fn key(key: u16, down: bool) {
    raw::key(key, down);
}

/// A picture of the part of the screen a window covers: width, height,
/// and rows of red, green and blue bytes.
#[must_use]
pub fn picture(window: Handle) -> Option<(u32, u32, Vec<u8>)> {
    raw::pixels(raw::place(window))
}
