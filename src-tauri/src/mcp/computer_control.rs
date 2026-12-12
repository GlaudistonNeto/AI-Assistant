use crate::mcp::ComputerAction;
use crate::mcp::McpTool;
use anyhow::{anyhow, Result};
use enigo::{Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
use std::sync::{Arc, Mutex};
use tauri::AppHandle;

pub struct ComputerControl {
    // Created on first use so that a missing display or permission problem
    // does not crash the app at startup.
    enigo: Arc<Mutex<Option<Enigo>>>,
    handle: AppHandle,
}

impl ComputerControl {
    pub fn new(handle: AppHandle) -> Self {
        Self {
            enigo: Arc::new(Mutex::new(None)),
            handle,
        }
    }

    /// Runs `action` with the shared input controller, creating it if needed.
    /// The lock is held only for the duration of the closure (never across an await).
    fn with_enigo<T>(&self, action: impl FnOnce(&mut Enigo) -> Result<T>) -> Result<T> {
        let mut guard = self
            .enigo
            .lock()
            .map_err(|_| anyhow!("Failed to lock input controller"))?;
        if guard.is_none() {
            let enigo = Enigo::new(&Settings::default())
                .map_err(|e| anyhow!("Could not initialise input control: {e}"))?;
            *guard = Some(enigo);
        }
        let enigo = guard
            .as_mut()
            .ok_or_else(|| anyhow!("Input controller unavailable"))?;
        action(enigo)
    }

    pub async fn execute_action(&self, action: ComputerAction) -> Result<String> {
        match action {
            ComputerAction::MouseMove { x, y } => {
                self.with_enigo(|enigo| {
                    enigo.move_mouse(x, y, Coordinate::Abs)?;
                    Ok(())
                })?;
                Ok(format!("Moved mouse to {}, {}", x, y))
            }
            ComputerAction::MouseClick { x, y, button } => {
                let target = match button.as_str() {
                    "left" => Button::Left,
                    "right" => Button::Right,
                    "middle" => Button::Middle,
                    other => return Err(anyhow!("Unknown mouse button: {other}")),
                };
                self.with_enigo(|enigo| {
                    enigo.move_mouse(x, y, Coordinate::Abs)?;
                    enigo.button(target, Direction::Click)?;
                    Ok(())
                })?;
                Ok(format!("Clicked {} at {}, {}", button, x, y))
            }
            ComputerAction::KeyPress { key } => {
                let parsed = parse_key(&key)?;
                self.with_enigo(|enigo| {
                    enigo.key(parsed, Direction::Click)?;
                    Ok(())
                })?;
                Ok(format!("Pressed key: {}", key))
            }
            ComputerAction::GetScreenshot => take_screenshot(&self.handle).await,
            ComputerAction::FocusWindow { window_title } => {
                platform::focus_window(&window_title)?;
                Ok(format!("Focused window: '{}'", window_title))
            }
            ComputerAction::GetActiveWindow => {
                let title = platform::get_active_window_title()?;
                Ok(format!("Active window: '{}'", title))
            }
            #[allow(unreachable_patterns)]
            _ => Ok("Action not yet implemented".to_string()),
        }
    }

    pub fn get_tools() -> Vec<McpTool> {
        vec![
            McpTool {
                name: "mouse_move".to_string(),
                description: "Moves the mouse to a specific X, Y coordinate.".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "x": { "type": "integer", "description": "X coordinate" },
                        "y": { "type": "integer", "description": "Y coordinate" }
                    },
                    "required": ["x", "y"]
                }),
                risk_level: "high".to_string(),
                annotations: None,
            },
            McpTool {
                name: "mouse_click".to_string(),
                description: "Clicks the mouse button at a specific X, Y coordinate.".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "x": { "type": "integer", "description": "X coordinate" },
                        "y": { "type": "integer", "description": "Y coordinate" },
                        "button": { "type": "string", "description": "left, right, or middle" }
                    },
                    "required": ["x", "y", "button"]
                }),
                risk_level: "high".to_string(),
                annotations: None,
            },
            McpTool {
                name: "key_press".to_string(),
                description: "Presses a specific key on the keyboard.".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "key": { "type": "string", "description": "The key name" }
                    },
                    "required": ["key"]
                }),
                risk_level: "high".to_string(),
                annotations: None,
            },
            McpTool {
                name: "get_screenshot".to_string(),
                description: "Takes a screenshot of the current screen.".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {}
                }),
                risk_level: "high".to_string(),
                annotations: None,
            },
            McpTool {
                name: "focus_window".to_string(),
                description: "Focuses a window by its title.".to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "window_title": { "type": "string", "description": "Title of the window to focus" }
                    },
                    "required": ["window_title"]
                }),
                risk_level: "high".to_string(),
                annotations: None,
            },
        ]
    }
}

/// Converts a key name such as "enter", "ctrl" or "a" into an enigo key.
fn parse_key(name: &str) -> Result<Key> {
    let trimmed = name.trim();
    let key = match trimmed.to_lowercase().as_str() {
        "enter" | "return" => Key::Return,
        "tab" => Key::Tab,
        "esc" | "escape" => Key::Escape,
        "backspace" => Key::Backspace,
        "delete" | "del" => Key::Delete,
        "space" => Key::Space,
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "shift" => Key::Shift,
        "ctrl" | "control" => Key::Control,
        "alt" => Key::Alt,
        "meta" | "win" | "super" | "cmd" => Key::Meta,
        _ => {
            let mut chars = trimmed.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Key::Unicode(c),
                _ => return Err(anyhow!("Unsupported key: {name}")),
            }
        }
    };
    Ok(key)
}

async fn take_screenshot(_handle: &AppHandle) -> Result<String> {

    // Currently using a mock implementation as the plugin is not yet fully configured
    Ok("Screenshot path: mock_path".to_string())
}

// Window functions. On Windows they call user32 directly, so no extra crate is needed.
#[cfg(target_os = "windows")]
mod platform {
    use anyhow::{anyhow, Result};
    use std::ffi::c_void;

    #[link(name = "user32")]
    extern "system" {
        fn GetForegroundWindow() -> *mut c_void;
        fn GetWindowTextW(hwnd: *mut c_void, text: *mut u16, max_count: i32) -> i32;
        fn FindWindowW(class_name: *const u16, window_name: *const u16) -> *mut c_void;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    }

    pub fn get_active_window_title() -> Result<String> {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.is_null() {
            return Err(anyhow!("No foreground window"));
        }
        let mut buffer = [0u16; 512];
        let len = unsafe { GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32) };
        if len <= 0 {
            return Ok(String::new());
        }
        Ok(String::from_utf16_lossy(&buffer[..len as usize])
            .trim()
            .to_string())
    }

    /// Focuses the top-level window whose title matches `title` exactly.
    pub fn focus_window(title: &str) -> Result<()> {
        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        let hwnd = unsafe { FindWindowW(std::ptr::null(), wide.as_ptr()) };
        if hwnd.is_null() {
            return Err(anyhow!("Window not found: {title}"));
        }
        if unsafe { SetForegroundWindow(hwnd) } == 0 {
            return Err(anyhow!("Windows did not allow focusing '{title}'"));
        }
        Ok(())
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use anyhow::{anyhow, Result};

    pub fn get_active_window_title() -> Result<String> {
        Err(anyhow!(
            "Reading the active window is not implemented on this platform"
        ))
    }

    pub fn focus_window(_title: &str) -> Result<()> {
        Err(anyhow!(
            "Focusing a window is not implemented on this platform"
        ))
    }
}
