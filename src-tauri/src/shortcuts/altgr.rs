// SPDX-FileCopyrightText: 2026 Ayush Prasad
// SPDX-License-Identifier: GPL-3.0-only

use std::{cell::RefCell, sync::Mutex, thread};
use tauri::AppHandle;
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::{
    Foundation::{LPARAM, LRESULT, WPARAM},
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

// On AltGr layouts Windows adds Ctrl to right Alt. Registering Ctrl+Alt globally
// would also steal the user's ordinary Ctrl+Alt combinations.
struct Binding {
    app: AppHandle,
    key: u32,
    modifiers: Modifiers,
    right_alt: bool,
    pressed: bool,
}

// Windows delivers the callback on the thread that installed the hook.
thread_local! {
    static BINDING: RefCell<Option<Binding>> = const { RefCell::new(None) };
}

// Keep the hook responsive while WebView2 creates or destroys the flyout.
static LISTENER: Mutex<Option<(u32, thread::JoinHandle<()>)>> = Mutex::new(None);

pub fn update(app: &AppHandle, shortcut: Option<Shortcut>) -> Result<(), String> {
    let mut listener = LISTENER.lock().unwrap();
    if let Some((id, worker)) = listener.take() {
        unsafe { PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0)) }
            .map_err(|e| e.to_string())?;
        let _ = worker.join();
    }
    let Some(shortcut) = shortcut
        .filter(|s| s.mods.contains(Modifiers::ALT) && !s.mods.contains(Modifiers::CONTROL))
    else {
        return Ok(());
    };
    let key = virtual_key(shortcut.key).ok_or("Unsupported right Alt shortcut.")?;
    let app = app.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = thread::Builder::new()
        .name("AltGr".into())
        .spawn(move || {
            BINDING.set(Some(Binding {
                app,
                key,
                modifiers: shortcut.mods,
                right_alt: false,
                pressed: false,
            }));
            unsafe {
                let mut msg = MSG::default();
                // Create the message queue before publishing the thread id.
                let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
                let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), None, 0) {
                    Ok(hook) => hook,
                    Err(e) => {
                        let _ = tx.send(Err(format!("Could not enable right Alt: {e}")));
                        return;
                    }
                };
                if tx.send(Ok(GetCurrentThreadId())).is_ok() {
                    while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                        DispatchMessageW(&msg);
                    }
                }
                let _ = UnhookWindowsHookEx(hook);
            }
        })
        .map_err(|e| e.to_string())?;
    let id = rx.recv().map_err(|e| e.to_string())??;
    *listener = Some((id, worker));
    Ok(())
}

fn down(key: VIRTUAL_KEY) -> bool {
    unsafe { GetAsyncKeyState(key.0 as i32) < 0 }
}

unsafe extern "system" fn on_key(code: i32, message: WPARAM, data: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // WH_KEYBOARD_LL supplies this structure for the duration of the callback.
        let event = unsafe { &*(data.0 as *const KBDLLHOOKSTRUCT) };
        let handled = BINDING.with_borrow_mut(|current| {
            let Some(binding) = current else { return false };
            if event.vkCode == VK_RMENU.0 as u32 {
                binding.right_alt = !event.flags.contains(LLKHF_UP);
                binding.pressed = false;
            }
            if event.vkCode != binding.key {
                return false;
            }
            if event.flags.contains(LLKHF_UP) {
                return std::mem::take(&mut binding.pressed);
            }
            if binding.pressed {
                return true;
            }
            if !binding.right_alt
                || down(VK_SHIFT) != binding.modifiers.contains(Modifiers::SHIFT)
                || (down(VK_LWIN) || down(VK_RWIN)) != binding.modifiers.contains(Modifiers::SUPER)
            {
                return false;
            }
            binding.pressed = true;
            super::activate(&binding.app);
            true
        });
        if handled {
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, code, message, data) }
}

// Match the virtual keys used by the global shortcut plugin for recorder keys.
fn virtual_key(key: Code) -> Option<u32> {
    let vk = match key {
        Code::Space => VK_SPACE,
        Code::Tab => VK_TAB,
        Code::Enter => VK_RETURN,
        Code::Backspace => VK_BACK,
        Code::Delete => VK_DELETE,
        Code::Insert => VK_INSERT,
        Code::Home => VK_HOME,
        Code::End => VK_END,
        Code::PageUp => VK_PRIOR,
        Code::PageDown => VK_NEXT,
        Code::ArrowLeft => VK_LEFT,
        Code::ArrowRight => VK_RIGHT,
        Code::ArrowUp => VK_UP,
        Code::ArrowDown => VK_DOWN,
        Code::Equal => VK_OEM_PLUS,
        Code::Minus => VK_OEM_MINUS,
        Code::Comma => VK_OEM_COMMA,
        Code::Period => VK_OEM_PERIOD,
        Code::Semicolon => VK_OEM_1,
        Code::Slash => VK_OEM_2,
        Code::Backquote => VK_OEM_3,
        Code::BracketLeft => VK_OEM_4,
        Code::Backslash => VK_OEM_5,
        Code::BracketRight => VK_OEM_6,
        Code::Quote => VK_OEM_7,
        _ => {
            let name = key.to_string();
            if let Some(ch) = name
                .strip_prefix("Key")
                .or_else(|| name.strip_prefix("Digit"))
            {
                return Some(ch.chars().next()? as u32);
            }
            if let Some(n) = name.strip_prefix("F") {
                return Some(VK_F1.0 as u32 + n.parse::<u32>().ok()? - 1);
            }
            return Some(VK_NUMPAD0.0 as u32 + name.strip_prefix("Numpad")?.parse::<u32>().ok()?);
        }
    };
    Some(vk.0 as u32)
}
