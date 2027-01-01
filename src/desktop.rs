use dioxus::prelude::*;
use wasm_bindgen::{closure::Closure, prelude::*, JsCast};
use crate::editor::TextEditor;
use crate::terminal::Terminal;

const DESKTOP_CSS: &str = r#"
    :root {
        --accent-color: #00ff66;
    }
    .theme-manager { padding: 20px; }
    .color-swatch { width: 30px; height: 30px; display: inline-block; cursor: pointer; border: 1px solid white; }

    .terminal-container { display: flex; flex-direction: column; height: 100%; font-family: monospace; }
    .terminal-output { flex: 1; overflow-y: auto; background: #000; color: #0f0; padding: 10px; }
    .terminal-input { background: #000; color: #0f0; border: none; outline: none; padding: 5px; }

    .editor-container { display: flex; flex-direction: column; height: 100%; }
    .editor-toolbar { padding: 5px; border-bottom: 1px solid var(--desktop-border); }
    .editor-layout { display: flex; flex: 1; gap: 5px; min-height: 0; }
    .editor-textarea, .editor-preview { flex: 1; padding: 10px; background: #0a0e17; color: white; border: 1px solid var(--desktop-border); overflow: auto; }

    .desktop {

        --desktop-accent: var(--accent-color);
        --desktop-accent-dark: #00cc55;
        --desktop-bg: #0a0e17;
        --desktop-surface: #111827;
        --desktop-border: #263445;
        --desktop-text-dim: #8892b0;
        --desktop-text: #d1d5db;
        position: fixed;
        inset: 0;
        isolation: isolate;
        width: 100vw;
        height: 100vh;
        height: 100dvh;
        overflow: hidden;
        color: var(--desktop-accent);
        background-color: var(--desktop-bg);
        background-image:
            linear-gradient(rgba(0, 255, 102, 0.035) 1px, transparent 1px),
            linear-gradient(90deg, rgba(0, 255, 102, 0.035) 1px, transparent 1px),
            radial-gradient(ellipse at 50% 0%, #14251e 0%, var(--desktop-bg) 65%);
        background-size: 32px 32px, 32px 32px, auto;
        font-family: "Courier New", Courier, monospace;
        user-select: none;
    }
    .desktop-menubar {
        position: relative;
        z-index: 2147483647;
        height: 46px;
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 0 20px;
        background: rgba(17, 24, 39, 0.96);
        border-bottom: 2px solid var(--desktop-accent);
        box-shadow: 0 4px 18px rgba(0, 255, 102, 0.08);
        font-size: 13px;
        font-weight: bold;
        letter-spacing: 1px;
    }
    .desktop-menubar span:first-child {
        text-shadow: 0 0 10px rgba(0, 255, 102, 0.45);
    }
    .desktop-menubar span:nth-child(2) {
        color: var(--desktop-text-dim);
        font-size: 11px;
    }
    .desktop-launcher-hint {
        margin: 0 0 6px 2px;
        color: var(--desktop-text-dim);
        font-size: 10px;
    }
    .desktop-exit {
        padding: 6px 10px;
        border: 1px solid var(--desktop-border);
        border-radius: 4px;
        color: var(--desktop-text);
        font-size: 11px;
        text-decoration: none;
    }
    .desktop-exit:hover, .desktop-exit:focus-visible {
        border-color: var(--desktop-accent);
        color: var(--desktop-accent);
        outline: none;
    }
    .desktop-icons {
        position: absolute;
        top: 66px;
        left: 16px;
        display: flex;
        flex-direction: column;
        gap: 8px;
    }
    .desktop-taskbar {
        position: absolute;
        z-index: 2147483647;
        right: 0;
        bottom: 0;
        left: 0;
        display: flex;
        gap: 6px;
        align-items: center;
        height: 50px;
        padding: 5px 10px;
        overflow-x: auto;
        border-top: 1px solid var(--desktop-border);
        background: rgba(17, 24, 39, 0.96);
    }
    .window-task-button {
        flex: 0 1 180px;
        min-width: 72px;
        max-width: 180px;
        height: 36px;
        padding: 0 10px;
        overflow: hidden;
        border: 1px solid var(--desktop-border);
        border-radius: 4px;
        background: rgba(0, 255, 102, 0.07);
        color: var(--desktop-text);
        font: inherit;
        font-size: 11px;
        text-overflow: ellipsis;
        white-space: nowrap;
    }
    .window-task-button.is-minimized {
        opacity: 0.65;
        background: transparent;
    }
    .window-task-button:focus-visible {
        outline: 2px solid var(--desktop-accent);
        outline-offset: 2px;
    }
    .desktop-app {
        width: 92px;
        min-height: 92px;
        border: 1px solid transparent;
        border-radius: 4px;
        background: transparent;
        color: var(--desktop-text);
        cursor: pointer;
        padding: 10px 5px;
        text-align: center;
        font: inherit;
        font-size: 11px;
        transition: background-color 0.18s, border-color 0.18s, transform 0.18s;
    }
    .desktop-app:hover {
        background: rgba(0, 255, 102, 0.08);
        border-color: rgba(0, 255, 102, 0.35);
        color: var(--desktop-accent);
        transform: translateY(-2px);
    }
    .desktop-app:focus-visible {
        outline: 2px solid var(--desktop-accent);
        outline-offset: 2px;
    }
    .desktop-app-icon {
        display: grid;
        place-items: center;
        margin: 0 auto 9px;
        width: 46px;
        height: 46px;
        border: 1px solid var(--desktop-accent);
        border-radius: 6px;
        background: rgba(0, 255, 102, 0.09);
        color: var(--desktop-accent);
        box-shadow: inset 0 0 14px rgba(0, 255, 102, 0.06), 0 0 12px rgba(0, 255, 102, 0.08);
        font-size: 20px;
        font-weight: bold;
    }
    .desktop-window {
        position: absolute;
        left: var(--window-x);
        top: var(--window-y);
        width: var(--window-w);
        height: var(--window-h);
        min-width: 280px;
        min-height: 180px;
        display: flex;
            flex-direction: column;
        overflow: visible;
        border: 1px solid var(--desktop-accent);
        border-radius: 6px;
        background: var(--desktop-surface);
        color: var(--desktop-text);
        box-shadow: 0 0 24px rgba(0, 255, 102, 0.12), 0 18px 50px rgba(0, 0, 0, 0.55);
        z-index: 10;
        animation: desktop-window-open 0.16s ease-out both;
    }
    .desktop-window.is-closing {
        pointer-events: none;
        animation: desktop-window-close 0.12s ease-in both;
    }
    .desktop-window.is-maximized {
        left: 0 !important;
        top: 46px !important;
        width: 100vw !important;
        height: calc(100vh - 96px) !important;
        height: calc(100dvh - 96px) !important;
        border-radius: 0;
        border-left: none;
        border-right: none;
        border-bottom: none;
        }
    .window-titlebar {
        min-height: 42px;
        flex-shrink: 0;
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 0 13px;
        background: var(--desktop-accent);
        color: var(--desktop-bg);
        border-bottom: 1px solid var(--desktop-accent-dark);
        border-radius: 5px 5px 0 0;
        cursor: move;
        user-select: none;
        touch-action: none;
        font-size: 12px;
        font-weight: bold;
        letter-spacing: 0.5px;
    }
    .desktop-window.is-maximized .window-titlebar {
        border-radius: 0;
        cursor: default;
    }
    .window-title {
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
        pointer-events: none;
    }
    .window-controls {
        display: flex;
        align-items: center;
        gap: 6px;
        flex-shrink: 0;
    }
    .window-btn {
        position: relative;
        width: 24px;
        height: 24px;
        padding: 0;
        border: 1px solid rgba(10, 14, 23, 0.45);
        border-radius: 4px;
        background: transparent;
        color: var(--desktop-bg);
        cursor: pointer;
    }
    .window-btn:hover {
        background: var(--desktop-bg);
        color: var(--desktop-accent);
    }
    .window-btn:focus-visible {
        outline: 2px solid var(--desktop-bg);
        outline-offset: 2px;
    }
    .window-maximize::before {
        content: "";
        position: absolute;
        inset: 6px;
        border: 2px solid currentColor;
        border-radius: 1px;
    }
    .window-maximize.is-restoring::before {
        inset: 7px 5px 5px 7px;
    }
    .window-maximize.is-restoring::after {
        content: "";
        position: absolute;
        inset: 5px 7px 7px 5px;
        border: 2px solid currentColor;
        border-right-color: transparent;
        border-bottom-color: transparent;
    }
    .window-minimize::before {
        content: "";
        position: absolute;
        top: 10px;
        left: 6px;
        width: 10px;
        height: 2px;
        background: currentColor;
    }
    .window-close::before,
    .window-close::after {
        content: "";
        position: absolute;
        top: 10px;
        left: 6px;
        width: 10px;
        height: 2px;
        background: currentColor;
        transform: rotate(45deg);
    }
    .window-close::after {
        transform: rotate(-45deg);
    }
    .window-content {
        flex: 1;
        min-height: 0;
        overflow: auto;
        padding: 22px;
        font-size: var(--desktop-font-size, 13px);
        line-height: 1.6;
        border-radius: 0 0 5px 5px;
        user-select: text;
    }
    .desktop-window.is-maximized .window-content {
        border-radius: 0;
    }
    .window-content h2 {
        margin: 0 0 16px;
        padding-bottom: 9px;
        border-bottom: 1px solid var(--desktop-border);
        color: var(--desktop-accent);
        font-size: 19px;
        text-shadow: 0 0 10px rgba(0, 255, 102, 0.18);
    }
    .window-content p {
        margin: 0 0 10px;
        color: var(--desktop-text);
    }
    .window-content p:last-child {
        margin-bottom: 0;
    }
    .resize-handle {
        position: absolute;
        z-index: 2;
        touch-action: none;
    }
    .resize-n  { top: -4px; left: 8px; right: 8px; height: 8px; cursor: ns-resize; }
    .resize-s  { bottom: -4px; left: 8px; right: 8px; height: 8px; cursor: ns-resize; }
    .resize-e  { right: -4px; top: 8px; bottom: 8px; width: 8px; cursor: ew-resize; }
    .resize-w  { left: -4px; top: 8px; bottom: 8px; width: 8px; cursor: ew-resize; }
    .resize-ne { top: -4px; right: -4px; width: 12px; height: 12px; cursor: nesw-resize; }
    .resize-nw { top: -4px; left: -4px; width: 12px; height: 12px; cursor: nwse-resize; }
    .resize-se { bottom: -4px; right: -4px; width: 14px; height: 14px; cursor: nwse-resize; }
    .resize-sw { bottom: -4px; left: -4px; width: 12px; height: 12px; cursor: nesw-resize; }
    .resize-se::after {
        content: "";
        position: absolute;
        right: 5px;
        bottom: 5px;
        width: 7px;
        height: 7px;
        border-right: 2px solid var(--desktop-accent);
        border-bottom: 2px solid var(--desktop-accent);
        opacity: 0.7;
        pointer-events: none;
    }
    @media (max-width: 640px), (max-height: 480px) {
        .desktop-menubar {
            padding: 0 12px;
        }
        .desktop-icons {
            top: 52px;
            right: 10px;
            bottom: auto;
            left: 10px;
            flex-direction: row;
            justify-content: flex-start;
            gap: 4px;
            padding: 6px;
            overflow-x: auto;
            border: 1px solid rgba(0, 255, 102, 0.3);
            border-radius: 6px;
            background: rgba(17, 24, 39, 0.94);
        }
        .desktop-app {
            flex: 0 0 min(82px, 25vw);
            width: min(82px, 25vw);
            min-height: 68px;
            padding: 7px 3px;
        }
        .desktop-taskbar {
            gap: 4px;
            padding: 5px;
        }
        .window-task-button {
            flex: 0 0 auto;
            min-width: 72px;
            max-width: 120px;
            padding: 0 7px;
            font-size: 10px;
        }
        .desktop-window {
            top: 150px;
            right: 10px;
            bottom: 58px;
            left: 10px;
            display: flex;
            width: auto;
            height: auto;
            min-width: 0;
            min-height: 0;
            flex-direction: column;
        }
        .resize-handle {
            display: none;
        }
        .window-titlebar {
            flex-shrink: 0;
        }
        .window-content {
            min-height: 0;
            flex: 1;
            overflow-y: auto;
            padding: 18px;
        }
    }
    .calc-input {
        width: 100%;
        padding: 10px;
        font-size: 18px;
        background: #0a0e17;
        border: 1px solid #263445;
        color: #d1d5db;
        text-align: right;
        margin-bottom: 10px;
        border-radius: 4px;
    }
    .calc-grid {
        display: grid;
        grid-template-columns: repeat(4, 1fr);
        gap: 5px;
    }
    .calc-btn {
        padding: 10px;
        background: #1f2937;
        border: 1px solid #263445;
        color: #d1d5db;
        cursor: pointer;
        border-radius: 4px;
        font-weight: bold;
    }
    .calc-btn:hover {
        background: #374151;
    }
    .calc-btn-op {
        background: #00ff66;
        color: #0a0e17;
    }
    .calc-btn-op:hover {
        background: #00cc55;
    }
    .desktop[data-wallpaper="dusk"] {
        --desktop-bg: #17111c;
        background-image: radial-gradient(ellipse at 70% 20%, #35243c, #17111c 68%);
    }
    .desktop[data-wallpaper="ocean"] {
        --desktop-bg: #0b1722;
        background-image: radial-gradient(ellipse at 70% 20%, #163c52, #0b1722 68%);
    }
    .desktop[data-wallpaper="plain"] {
        background-image: none;
    }
    .desktop-launcher {
        box-sizing: border-box;
        width: 160px;
        margin: 0 0 4px;
        padding: 7px 9px;
        border: 1px solid var(--desktop-border);
        border-radius: 4px;
        background: var(--desktop-surface);
        color: var(--desktop-text);
        font: inherit;
    }
    .desktop-status {
        flex: 1;
        min-width: 0;
        margin: 0 12px;
        overflow: hidden;
        color: var(--desktop-text-dim);
        font-size: 11px;
        text-overflow: ellipsis;
        white-space: nowrap;
    }
    .desktop-editor {
        box-sizing: border-box;
        width: 100%;
        min-height: 150px;
        resize: vertical;
        padding: 10px;
        border: 1px solid var(--desktop-border);
        border-radius: 4px;
        background: #0a0e17;
        color: var(--desktop-text);
        font: inherit;
    }
    .desktop-file-list {
        display: grid;
        gap: 8px;
        padding: 0;
        list-style: none;
    }
    .desktop-file-list a {
        color: var(--desktop-accent);
    }
    .desktop-action {
        margin: 8px 8px 8px 0;
        padding: 7px 10px;
        border: 1px solid var(--desktop-border);
        border-radius: 4px;
        background: #1f2937;
        color: var(--desktop-text);
        cursor: pointer;
    }
    .desktop-action:focus-visible {
        outline: 2px solid var(--desktop-accent);
        outline-offset: 2px;
    }
    .desktop-game-frame {
        width: 100%;
        height: 100%;
        min-height: 240px;
        border: 1px solid var(--desktop-border);
        background: #fff;
    }
    @keyframes desktop-window-open {
        from { opacity: 0; transform: translateY(7px) scale(0.985); }
        to { opacity: 1; transform: translateY(0) scale(1); }
    }
    @keyframes desktop-window-close {
        from { opacity: 1; transform: scale(1); }
        to { opacity: 0; transform: scale(0.98); }
    }
    @media (prefers-reduced-motion: reduce) {
        .desktop-window { animation-duration: 1ms; }
        .desktop-window.is-closing { animation-duration: 1ms; }
        .desktop-app { transition: none; }
    }
"#;

const MENUBAR_HEIGHT: f64 = 46.0;
const TASKBAR_HEIGHT: f64 = 50.0;
const MIN_WINDOW_WIDTH: f64 = 280.0;
const MIN_WINDOW_HEIGHT: f64 = 180.0;
const DEFAULT_WINDOW_WIDTH: f64 = 540.0;
const DEFAULT_WINDOW_HEIGHT: f64 = 380.0;
const MAX_RESTORED_WINDOWS: usize = 12;

fn storage() -> Result<web_sys::Storage, String> {
    web_sys::window()
        .ok_or_else(|| "Nettleservinduet er ikke tilgjengelig.".to_string())?
        .local_storage()
        .map_err(|_| "Kunne ikke åpne nettleserlagring.".to_string())?
        .ok_or_else(|| "Nettleserlagring er slått av.".to_string())
}

fn read_saved(key: &str) -> Result<Option<String>, String> {
    storage()?
        .get_item(key)
        .map_err(|_| "Kunne ikke lese lagrede data.".to_string())
}

fn save_value(key: &str, value: &str) -> Result<(), String> {
    storage()?
        .set_item(key, value)
        .map_err(|_| "Lagringen er full eller blokkert av nettleseren.".to_string())
}

fn save_user_text(key: &str, value: &str) -> Result<(), String> {
    if value.len() > 131_072 {
        return Err("Teksten er for stor. Maksimal størrelse er 128 KiB.".to_string());
    }
    save_value(key, value)
}

fn load_setting(key: &str, default: &str, allowed: &[&str]) -> (String, Option<String>) {
    match read_saved(key) {
        Ok(Some(value)) if allowed.contains(&value.as_str()) => (value, None),
        Ok(_) => (default.to_string(), None),
        Err(error) => (default.to_string(), Some(error)),
    }
}

fn viewport_size() -> (f64, f64) {
                    if let Some(window) = web_sys::window() {
        let w = window
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1280.0);
        let h = window
            .inner_height()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(720.0);
        (w, h)
    } else {
        (1280.0, 720.0)
                            }
                        }

fn eval_math(expr: &str) -> String {
    match meval::eval_str(expr) {
        Ok(res) => {
            if res.is_finite() {
                res.to_string()
            } else {
                "Ugyldig".to_string()
            }
        }
        Err(_) => "Ugyldig uttrykk".to_string(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum AppType {
    Calculator,
    SystemMonitor,
    FileExplorer,
    TextEditor,
    Terminal,
    ThemeManager,
    Notes,
    Tasks,
    Games,
}

impl AppType {
    fn title(self) -> &'static str {
        match self {
            Self::Calculator => "Kalkulator",
            Self::SystemMonitor => "Systemstatus",
            Self::FileExplorer => "Filutforsker",
            Self::TextEditor => "MATS Editor",
            Self::Terminal => "MATS-SH",
            Self::ThemeManager => "Innstillinger",
            Self::Notes => "Notater",
            Self::Tasks => "Oppgaver",
            Self::Games => "Spill",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Calculator => "calculator",
            Self::SystemMonitor => "system",
            Self::FileExplorer => "files",
            Self::TextEditor => "editor",
            Self::Terminal => "terminal",
            Self::ThemeManager => "settings",
            Self::Notes => "notes",
            Self::Tasks => "tasks",
            Self::Games => "games",
        }
    }

    fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "calculator" => Self::Calculator,
            "system" => Self::SystemMonitor,
            "files" => Self::FileExplorer,
            "editor" => Self::TextEditor,
            "terminal" => Self::Terminal,
            "settings" => Self::ThemeManager,
            "notes" => Self::Notes,
            "tasks" => Self::Tasks,
            "games" => Self::Games,
            _ => return None,
        })
    }
}

fn restore_windows() -> Result<Vec<DesktopWindow>, String> {
    let Some(saved) = read_saved("mats-os-workspace")? else {
        return Ok(Vec::new());
    };
    let (vw, vh) = viewport_size();
    let mut windows = Vec::new();
    for record in saved.split(';').take(MAX_RESTORED_WINDOWS) {
        let mut fields = record.split(',');
        let (Some(id), Some(app), Some(x), Some(y), Some(w), Some(h), Some(maximized)) = (
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
        ) else {
            continue;
        };
        let minimized = fields.next().unwrap_or("0") == "1";
        let (Ok(id), Some(app_type), Ok(x), Ok(y), Ok(w), Ok(h)) = (
            id.parse::<usize>(),
            AppType::from_key(app),
            x.parse::<f64>(),
            y.parse::<f64>(),
            w.parse::<f64>(),
            h.parse::<f64>(),
        ) else {
            continue;
        };
        if ![x, y, w, h].iter().all(|value| value.is_finite()) {
            continue;
        }
        let x = x.clamp(0.0, (vw - MIN_WINDOW_WIDTH).max(0.0));
        let y = y.clamp(MENUBAR_HEIGHT, (vh - MIN_WINDOW_HEIGHT).max(MENUBAR_HEIGHT));
        let w = w.clamp(MIN_WINDOW_WIDTH, (vw - x).max(MIN_WINDOW_WIDTH));
        let h = h.clamp(MIN_WINDOW_HEIGHT, (vh - y - TASKBAR_HEIGHT).max(MIN_WINDOW_HEIGHT));
        let maximized = maximized == "1";
        windows.push(DesktopWindow {
            id,
            app_type,
            x,
            y,
            w,
            h,
            z: 10 + windows.len(),
            maximized,
            minimized,
            closing: false,
            restore_rect: maximized.then_some((x, y, w, h)),
        });
    }
    Ok(windows)
}

fn save_windows(windows: &[DesktopWindow]) -> Result<(), String> {
    let saved = windows
        .iter()
        .filter(|window| !window.closing)
        .take(MAX_RESTORED_WINDOWS)
        .map(|window| {
            format!(
                "{},{},{:.1},{:.1},{:.1},{:.1},{},{}",
                window.id,
                window.app_type.key(),
                window.x,
                window.y,
                window.w,
                window.h,
                if window.maximized { 1 } else { 0 },
                if window.minimized { 1 } else { 0 }
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    save_value("mats-os-workspace", &saved)
}

fn check_api_status<F>(mut on_status: F)
where
    F: FnMut(String) + Clone + 'static,
{
    let Some(window) = web_sys::window() else {
        on_status("Nettleservinduet er ikke tilgjengelig.".to_string());
        return;
    };
    on_status("Sjekker API-et… Du kan fortsette å bruke skrivebordet.".to_string());
    let request = window.fetch_with_str("/api/posts");
    let mut success_status = on_status.clone();
    let succeeded = Closure::<dyn FnMut(JsValue) -> JsValue>::new(move |value| {
        let message = match value.dyn_into::<web_sys::Response>() {
            Ok(response) if response.ok() => {
                format!("API tilgjengelig (HTTP {}).", response.status())
            }
            Ok(response) => format!("API svarte med HTTP {}.", response.status()),
            Err(_) => "API-et svarte med et uventet svar.".to_string(),
        };
        success_status(message);
        JsValue::UNDEFINED
    });
    let failed = Closure::<dyn FnMut(JsValue) -> JsValue>::new(move |_| {
        on_status("API-et kunne ikke nås. Sjekk nettforbindelsen og prøv igjen.".to_string());
        JsValue::UNDEFINED
    });
    let _ = request.then2(&succeeded, &failed);
    succeeded.forget();
    failed.forget();
}

fn app_matches(search: &str, label: &str) -> bool {
    search.trim().is_empty() || label.to_lowercase().contains(&search.trim().to_lowercase())
}

fn app_for_query(search: &str) -> Option<AppType> {
    let query = search.trim().to_lowercase();
    if query.is_empty() {
        return None;
    }
    [
        (AppType::Calculator, "kalkulator calculator calc"),
        (AppType::SystemMonitor, "system status"),
        (AppType::FileExplorer, "filer filerutforsker"),
        (AppType::TextEditor, "editor"),
        (AppType::Terminal, "terminal"),
        (AppType::ThemeManager, "innstillinger tema"),
        (AppType::Notes, "notater notat"),
        (AppType::Tasks, "oppgaver oppgave"),
        (AppType::Games, "spill"),
    ]
    .into_iter()
    .find(|(_, labels)| labels.split_whitespace().any(|label| label.starts_with(&query)))
    .map(|(app, _)| app)
}

#[component]
fn NotesApp() -> Element {
    let (saved_note, load_error) = match read_saved("mats-os-notes") {
        Ok(note) => (note.unwrap_or_default(), None),
        Err(error) => (String::new(), Some(error)),
    };
    let mut note = use_signal(|| saved_note);
    let mut status = use_signal(|| {
        load_error.unwrap_or_else(|| "Notatene lagres bare i denne nettleseren.".to_string())
    });
    rsx! {
        h2 { "Notater" }
        p { "Notatene er private for denne nettleseren og synkroniseres ikke til serveren." }
        textarea {
            class: "desktop-editor",
            aria_label: "Notat",
            value: "{note}",
            oninput: move |event| {
                note.set(event.value());
                status.set("Ulagrede endringer.".to_string());
            },
        }
        button {
            class: "desktop-action",
            onclick: move |_| {
                status.set(match save_user_text("mats-os-notes", &note.read()) {
                    Ok(()) => "Notatet er lagret.".to_string(),
                    Err(error) => format!("Kunne ikke lagre: {error}"),
                });
            },
            "Lagre notat"
        }
        p { role: "status", aria_live: "polite", "{status}" }
    }
}

#[component]
fn TasksApp() -> Element {
    let (saved_tasks, load_error) = match read_saved("mats-os-tasks") {
        Ok(tasks) => (tasks.unwrap_or_default(), None),
        Err(error) => (String::new(), Some(error)),
    };
    let mut tasks = use_signal(|| saved_tasks);
    let mut status = use_signal(|| {
        load_error.unwrap_or_else(|| "Oppgavelisten lagres bare i denne nettleseren.".to_string())
    });
    rsx! {
        h2 { "Oppgaver" }
        p { "Skriv én oppgave per linje. Innholdet forlater ikke nettleseren." }
        textarea {
            class: "desktop-editor",
            aria_label: "Oppgaveliste",
            placeholder: "Én oppgave per linje",
            value: "{tasks}",
            oninput: move |event| {
                tasks.set(event.value());
                status.set("Ulagrede endringer.".to_string());
            },
        }
        button {
            class: "desktop-action",
            onclick: move |_| {
                status.set(match save_user_text("mats-os-tasks", &tasks.read()) {
                    Ok(()) => "Oppgavene er lagret.".to_string(),
                    Err(error) => format!("Kunne ikke lagre: {error}"),
                });
            },
            "Lagre oppgaver"
        }
        p { role: "status", aria_live: "polite", "{status}" }
    }
}

#[component]
fn SystemMonitor() -> Element {
    let mut status = use_signal(|| "API-status er ikke kontrollert ennå.".to_string());
    let online = web_sys::window()
        .map(|window| window.navigator().on_line())
        .unwrap_or(false);
    let network_status = if online { "tilkoblet" } else { "frakoblet" };
    rsx! {
        h2 { "Systemstatus" }
        p { "MATS-OS kjører som en nettleserbasert Rust/WASM-app." }
        p { "Nettleserens nettverksindikator: {network_status}." }
        p { "Lokal lagring: nettleserens localStorage; ingen tilgang til enhetsfiler." }
        button {
            class: "desktop-action",
            onclick: move |_| check_api_status(move |message| status.set(message)),
            "Test API-forbindelse"
        }
        p { role: "status", aria_live: "polite", "{status}" }
    }
}

#[component]
fn FileExplorer() -> Element {
    rsx! {
        h2 { "Prosjektfiler" }
        p { "Dette er en trygg liste over publisert innhold. Den viser ikke lokale filer eller serverens filsystem." }
        ul { class: "desktop-file-list",
            li { a { href: "/spillhub.html", target: "_blank", rel: "noopener", "Spillhub" } }
            li { a { href: "/loading.html", target: "_blank", rel: "noopener", "Loading Simulator" } }
            li { a { href: "/prosjekter.html", target: "_blank", rel: "noopener", "Prosjekter" } }
            li { a { href: "/blogg.html", target: "_blank", rel: "noopener", "Blogg" } }
            li { a { href: "/md/veileding.md", target: "_blank", rel: "noopener", "Brukerveiledning" } }
            li { a { href: "/md/Rentekst.txt", target: "_blank", rel: "noopener", "Rentekst" } }
        }
    }
}

#[component]
fn GameHub() -> Element {
    let mut selected = use_signal(|| "/loading.html".to_string());
    let mut status = use_signal(|| "Velg et spill for å starte.".to_string());
    let games = [
        ("/loading.html", "Loading Simulator"),
        ("/spill_cursor.html", "Cursor"),
        ("/4_på_rad_spill.html", "Fire på rad"),
        ("/spill_css.html", "CSS-spill"),
        ("/spill_captcha.html", "Captcha"),
        ("/stigespill.html", "Heis og zipline"),
    ];
    rsx! {
        h2 { "Spill" }
        p { "Spillene åpnes her i et eget vindu. Loading Simulator viser også den eksisterende poengtavlen." }
        div { class: "game-toolbar",
            for (url, title) in games {
                button {
                    class: "desktop-action",
                    onclick: move |_| {
                        selected.set(url.to_string());
                        status.set(format!("Laster {title}…"));
                    },
                    "{title}"
                }
            }
        }
        p { role: "status", aria_live: "polite", "{status}" }
        iframe {
            class: "desktop-game-frame",
            src: "{selected}",
            title: "MATS-OS-spill",
            onload: move |_| status.set("Spillvisningen er lastet.".to_string()),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ResizeDir {
    N,
    S,
    E,
    W,
    NE,
    NW,
    SE,
    SW,
}

#[derive(Clone, Copy, PartialEq)]
enum Interaction {
    Drag {
        id: usize,
        offset_x: f64,
        offset_y: f64,
                },
    Resize {
        id: usize,
        dir: ResizeDir,
        start_mouse_x: f64,
        start_mouse_y: f64,
        start_x: f64,
        start_y: f64,
        start_w: f64,
        start_h: f64,
            },
                        }

#[derive(Clone, PartialEq)]
struct DesktopWindow {
    id: usize,
    app_type: AppType,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    z: usize,
    maximized: bool,
    minimized: bool,
    closing: bool,
    restore_rect: Option<(f64, f64, f64, f64)>,
}
#[component]
pub fn ThemeManager(
    accent: String,
    wallpaper: String,
    font_size: String,
    on_change: EventHandler<(String, String)>,
) -> Element {
    let accent_colors = ["#00ff66", "#62cfff", "#ff79c6", "#ffc857"];
    rsx! {
        div { class: "theme-manager",
            h2 { "Innstillinger" }
            p { "Aksentfarge" }
            div {
                for color in accent_colors {
                    button {
                        class: "color-swatch",
                        aria_label: "Velg aksentfarge {color}",
                        title: "Velg aksentfarge",
                        style: "background: {color};",
                        onclick: move |_| on_change.call(("accent".to_string(), color.to_string())),
                    }
                }
            }
            p { "Bakgrunn" }
            div {
                for (value, label) in [("default", "Terminal"), ("dusk", "Skumring"), ("ocean", "Hav"), ("plain", "Enkel")] {
                    button {
                        class: "desktop-action",
                        aria_pressed: "{wallpaper == value}",
                        onclick: move |_| on_change.call(("wallpaper".to_string(), value.to_string())),
                        "{label}"
                    }
                }
            }
            p { "Tekststørrelse" }
            div {
                for (value, label) in [("12px", "Liten"), ("14px", "Normal"), ("16px", "Stor")] {
                    button {
                        class: "desktop-action",
                        aria_pressed: "{font_size == value}",
                        onclick: move |_| on_change.call(("font_size".to_string(), value.to_string())),
                        "{label}"
                    }
                }
            }
        }
    }
}

#[component]
fn WindowComponent(
    window: DesktopWindow,
    accent: String,
    wallpaper: String,
    font_size: String,
    on_settings: EventHandler<(String, String)>,
    on_focus: EventHandler<usize>,
    on_minimize: EventHandler<usize>,
    on_close_start: EventHandler<usize>,
    on_close_finish: EventHandler<usize>,
    on_toggle_maximize: EventHandler<usize>,
    on_drag_start: EventHandler<(usize, f64, f64)>,
    on_resize_start: EventHandler<(usize, ResizeDir, f64, f64)>,
) -> Element {
    let mut input = use_signal(|| String::new());
    let win_class = match (window.maximized, window.closing) {
        (true, true) => "desktop-window is-maximized is-closing",
        (true, false) => "desktop-window is-maximized",
        (false, true) => "desktop-window is-closing",
        (false, false) => "desktop-window",
    };
    let is_closing = window.closing;
    let max_class = if window.maximized {
        "window-btn window-maximize is-restoring"
    } else {
        "window-btn window-maximize"
    };
    let max_label = if window.maximized {
        "Gjenopprett vindu"
    } else {
        "Maksimer vindu"
    };

    rsx! {
        div {
            class: "{win_class}",
            role: "dialog",
            aria_label: "{window.app_type.title()}",
            style: "--window-x: {window.x}px; --window-y: {window.y}px; --window-w: {window.w}px; --window-h: {window.h}px; z-index: {window.z};",
            onpointerdown: move |_| on_focus.call(window.id),
            onanimationend: move |_| {
                if is_closing {
                    on_close_finish.call(window.id);
                }
            },
            div {
                class: "window-titlebar",
                ondoubleclick: move |_| on_toggle_maximize.call(window.id),
                onpointerdown: move |event| {
                    if event.data.trigger_button() != Some(dioxus::html::input_data::MouseButton::Primary) {
                        return;
                    }
                    on_focus.call(window.id);
                    let point = event.data.client_coordinates();
                    on_drag_start.call((window.id, point.x as f64, point.y as f64));
                },
                span { class: "window-title", "{window.app_type.title()}" }
                div {
                    class: "window-controls",
                    onpointerdown: move |event| event.stop_propagation(),
                    ondoubleclick: move |event| event.stop_propagation(),
                    button {
                        class: "window-btn window-minimize",
                        aria_label: "Minimer vindu",
                        title: "Minimer vindu",
                        onclick: move |_| {
                            on_focus.call(window.id);
                            on_minimize.call(window.id);
                        },
                    }
                    button {
                        class: "{max_class}",
                        aria_label: "{max_label}",
                        title: "{max_label}",
                        onclick: move |_| {
                            on_focus.call(window.id);
                            on_toggle_maximize.call(window.id);
                        },
                    }
                button {
                        class: "window-btn window-close",
                        aria_label: "Lukk vindu",
                        title: "Lukk vindu",
                        onclick: move |_| {
                            on_focus.call(window.id);
                            on_close_start.call(window.id);
                        },
                }
                }
            }
            div { class: "window-content",
                match window.app_type {
                    AppType::Calculator => rsx! {
                        input {
                            class: "calc-input",
                            value: "{input}",
                            onkeydown: move |e| {
                                if e.key().to_string() == "Enter" {
                                    let current_val = input.read().clone();
                                    input.set(eval_math(&current_val));
                }
                    },
                            oninput: move |e| input.set(e.value())
                }
                        div { class: "calc-grid",
                            for v in ["7", "8", "9", "/", "4", "5", "6", "*", "1", "2", "3", "-", "0", ".", "=", "+", "C", "^", "(", ")", "←"] {
                                {
                                    let btn_class = if ["=", "+", "-", "*", "/"].contains(&v) { "calc-btn calc-btn-op" } else { "calc-btn" };
                                    rsx! {
                button {
                                            class: "{btn_class}",
                                            onclick: move |_| {
                                                let mut val = input.write();
                                                match v {
                                                    "=" => *val = eval_math(&val),
                                                    "C" => val.clear(),
                                                    "←" => { val.pop(); },
                                                    _ => val.push_str(v),
            }
                    },
                                            "{v}"
        }
    }
}
}
}
                    },
                    AppType::SystemMonitor => rsx! { SystemMonitor {} },
                    AppType::FileExplorer => rsx! { FileExplorer {} },
                    AppType::TextEditor => rsx! { TextEditor {} },
                    AppType::Terminal => rsx! { Terminal {} },
                    AppType::ThemeManager => rsx! {
                        ThemeManager {
                            accent: accent.clone(),
                            wallpaper: wallpaper.clone(),
                            font_size: font_size.clone(),
                            on_change: on_settings.clone(),
                        }
                    },
                    AppType::Notes => rsx! { NotesApp {} },
                    AppType::Tasks => rsx! { TasksApp {} },
                    AppType::Games => rsx! { GameHub {} },
                }
            }
            if !window.maximized {
                for (cls, dir) in [
                    ("resize-handle resize-n", ResizeDir::N),
                    ("resize-handle resize-s", ResizeDir::S),
                    ("resize-handle resize-e", ResizeDir::E),
                    ("resize-handle resize-w", ResizeDir::W),
                    ("resize-handle resize-ne", ResizeDir::NE),
                    ("resize-handle resize-nw", ResizeDir::NW),
                    ("resize-handle resize-se", ResizeDir::SE),
                    ("resize-handle resize-sw", ResizeDir::SW),
                ] {
                    div {
                        class: "{cls}",
                        onpointerdown: move |event| {
                            event.stop_propagation();
                            on_focus.call(window.id);
                            let point = event.data.client_coordinates();
                            on_resize_start.call((window.id, dir, point.x as f64, point.y as f64));
                        },
                    }
                }
            }
        }
    }
}

#[component]
pub fn App() -> Element {
    let (restored_windows, restore_error) = match restore_windows() {
        Ok(windows) => (windows, None),
        Err(error) => (Vec::new(), Some(error)),
    };
    let next_id_value = restored_windows.iter().map(|window| window.id).max().unwrap_or(0) + 1;
    let next_z_value = restored_windows.iter().map(|window| window.z).max().unwrap_or(10);
    let (accent_value, accent_error) = load_setting("mats-os-accent", "#00ff66", &["#00ff66", "#62cfff", "#ff79c6", "#ffc857"]);
    let (wallpaper_value, wallpaper_error) = load_setting("mats-os-wallpaper", "default", &["default", "dusk", "ocean", "plain"]);
    let (font_size_value, font_size_error) = load_setting("mats-os-font-size", "14px", &["12px", "14px", "16px"]);
    let initial_error = restore_error
        .or(accent_error)
        .or(wallpaper_error)
        .or(font_size_error);
    let mut windows = use_signal(|| restored_windows);
    let mut next_id = use_signal(|| next_id_value);
    let mut next_z = use_signal(|| next_z_value);
    let mut interaction = use_signal(|| None::<Interaction>);
    let mut notice = use_signal(|| {
        initial_error.unwrap_or_else(|| "Arbeidsområdet er klart.".to_string())
    });
    let mut accent = use_signal(|| accent_value);
    let mut wallpaper = use_signal(|| wallpaper_value);
    let mut font_size = use_signal(|| font_size_value);
    let mut app_filter = use_signal(String::new);

    let mut bring_to_front = move |id: usize| {
        let z = *next_z.read() + 1;
        next_z.set(z);
        if let Some(window) = windows.write().iter_mut().find(|w| w.id == id) {
            window.z = z;
        }
    };

    let mut toggle_maximize = move |id: usize| {
        let mut wins = windows.write();
        if let Some(window) = wins.iter_mut().find(|w| w.id == id) {
            if window.maximized {
                window.maximized = false;
                if let Some((x, y, w, h)) = window.restore_rect.take() {
                    window.x = x;
                    window.y = y;
                    window.w = w;
                    window.h = h;
                }
            } else {
                window.restore_rect = Some((window.x, window.y, window.w, window.h));
                window.maximized = true;
            }
        }
        notice.set(match save_windows(&windows.read()) {
            Ok(()) => "Vinduets størrelse er lagret.".to_string(),
            Err(error) => format!("Kunne ikke lagre vinduet: {error}"),
        });
    };

    let mut launch = move |app_type: AppType| {
        if windows.read().len() >= MAX_RESTORED_WINDOWS {
            notice.set(format!("Maksimalt {MAX_RESTORED_WINDOWS} vinduer. Lukk et vindu først."));
            return;
        }
        let id = *next_id.read();
        next_id += 1;
        let z = *next_z.read() + 1;
        next_z.set(z);
        let (vw, vh) = viewport_size();
        let w = DEFAULT_WINDOW_WIDTH.min((vw - 32.0).max(MIN_WINDOW_WIDTH));
        let h = DEFAULT_WINDOW_HEIGHT
            .min((vh - MENUBAR_HEIGHT - TASKBAR_HEIGHT - 32.0).max(MIN_WINDOW_HEIGHT));
        let offset = ((id - 1) % 5) as f64 * 32.0;
        let x = (170.0 + offset).clamp(10.0, (vw - w - 10.0).max(10.0));
        let y = (90.0 + offset).clamp(
            MENUBAR_HEIGHT + 10.0,
            (vh - h - TASKBAR_HEIGHT - 10.0).max(MENUBAR_HEIGHT + 10.0),
        );
        windows.write().push(DesktopWindow {
            id,
            app_type,
            x,
            y,
            w,
            h,
            z,
            maximized: false,
            minimized: false,
            closing: false,
            restore_rect: None,
        });
        notice.set(match save_windows(&windows.read()) {
            Ok(()) => format!("{} åpnet.", app_type.title()),
            Err(error) => format!("{} åpnet, men kunne ikke lagre arbeidsområdet: {error}", app_type.title()),
        });
    };

    rsx! {
        style { "{DESKTOP_CSS}" }
        div {
            class: "desktop",
            data_wallpaper: "{wallpaper}",
            style: "--accent-color: {accent}; --desktop-font-size: {font_size};",
            onpointermove: move |event| {
                let Some(active) = *interaction.read() else {
                    return;
                };
                let point = event.data.client_coordinates();
                let mx = point.x as f64;
                let my = point.y as f64;
                let (vw, vh) = viewport_size();

                match active {
                    Interaction::Drag { id, offset_x, offset_y } => {
                        let mut wins = windows.write();
                        if let Some(window) = wins.iter_mut().find(|w| w.id == id) {
                            if window.maximized {
                                // Å dra i et maksimert vindu gjenoppretter det under pekeren
                                let (_, _, rw, rh) = window
                                    .restore_rect
                                    .take()
                                    .unwrap_or((window.x, window.y, DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT));
                                let ratio = if vw > 0.0 { (mx / vw).clamp(0.1, 0.9) } else { 0.5 };
                                let new_x = (mx - rw * ratio).clamp(0.0, (vw - rw).max(0.0));
                                let new_y = (my - 20.0).clamp(
                                    MENUBAR_HEIGHT,
                                    (vh - TASKBAR_HEIGHT - 42.0).max(MENUBAR_HEIGHT),
                                );
                                window.maximized = false;
                                window.w = rw;
                                window.h = rh;
                                window.x = new_x;
                                window.y = new_y;
                                drop(wins);
                                interaction.set(Some(Interaction::Drag {
                                    id,
                                    offset_x: mx - new_x,
                                    offset_y: my - new_y,
                                }));
                            } else {
                                let max_x = (vw - 80.0).max(0.0);
                                let min_x = -(window.w - 80.0).max(0.0);
                                let max_y = (vh - TASKBAR_HEIGHT - 42.0).max(MENUBAR_HEIGHT);
                                window.x = (mx - offset_x).clamp(min_x, max_x);
                                window.y = (my - offset_y).clamp(MENUBAR_HEIGHT, max_y);
                            }
                        }
                    }
                    Interaction::Resize {
                        id,
                        dir,
                        start_mouse_x,
                        start_mouse_y,
                        start_x,
                        start_y,
                        start_w,
                        start_h,
                    } => {
                        let dx = mx - start_mouse_x;
                        let dy = my - start_mouse_y;
                        let mut x = start_x;
                        let mut y = start_y;
                        let mut w = start_w;
                        let mut h = start_h;

                        if matches!(dir, ResizeDir::E | ResizeDir::NE | ResizeDir::SE) {
                            w = (start_w + dx).clamp(MIN_WINDOW_WIDTH, (vw - start_x).max(MIN_WINDOW_WIDTH));
                        }
                        if matches!(dir, ResizeDir::S | ResizeDir::SE | ResizeDir::SW) {
                            h = (start_h + dy).clamp(
                                MIN_WINDOW_HEIGHT,
                                (vh - TASKBAR_HEIGHT - start_y).max(MIN_WINDOW_HEIGHT),
                            );
                        }
                        if matches!(dir, ResizeDir::W | ResizeDir::NW | ResizeDir::SW) {
                            let max_left = start_x + start_w - MIN_WINDOW_WIDTH;
                            x = (start_x + dx).clamp(0.0, max_left);
                            w = start_w + (start_x - x);
                        }
                        if matches!(dir, ResizeDir::N | ResizeDir::NE | ResizeDir::NW) {
                            let max_top = start_y + start_h - MIN_WINDOW_HEIGHT;
                            y = (start_y + dy).clamp(MENUBAR_HEIGHT, max_top);
                            h = start_h + (start_y - y);
                        }

                        if let Some(window) = windows.write().iter_mut().find(|win| win.id == id) {
                            window.x = x;
                            window.y = y;
                            window.w = w;
                            window.h = h;
                        }
                    }
                }
            },
            onpointerup: move |_| {
                if interaction.read().is_some() {
                    interaction.set(None);
                    notice.set(match save_windows(&windows.read()) {
                        Ok(()) => "Vindusplasseringen er lagret.".to_string(),
                        Err(error) => format!("Kunne ikke lagre vinduet: {error}"),
                    });
                }
            },
            onpointercancel: move |_| interaction.set(None),
            onmouseleave: move |_| interaction.set(None),
            header { class: "desktop-menubar",
                span { "MATS-OS" }
                span { "V2.0 // Rust" }
                span { class: "desktop-status", role: "status", aria_live: "polite", "{notice}" }
                a { class: "desktop-exit", href: "/", "Exit desktop" }
            }
            nav { class: "desktop-icons", aria_label: "Program",
                input {
                    class: "desktop-launcher",
                    aria_label: "Søk etter apper",
                    placeholder: "Søk apper…",
                    value: "{app_filter}",
                    oninput: move |event| app_filter.set(event.value()),
                    onkeydown: move |event| {
                        if event.key() == "Enter" {
                            if let Some(app) = app_for_query(&app_filter.read()) {
                                launch(app);
                            } else {
                                notice.set("Fant ingen app med det navnet. Søk eller velg en app under.".to_string());
                            }
                        }
                    },
                }
                small { class: "desktop-launcher-hint", "Søk og trykk Enter for å åpne" }
                if app_matches(&app_filter.read(), "Kalkulator") {
                    button { class: "desktop-app", onclick: move |_| launch(AppType::Calculator),
                        span { class: "desktop-app-icon", "1" } span { "Kalkulator" }
                    }
                }
                if app_matches(&app_filter.read(), "System") {
                    button { class: "desktop-app", onclick: move |_| launch(AppType::SystemMonitor),
                        span { class: "desktop-app-icon", "S" } span { "System" }
                    }
                }
                if app_matches(&app_filter.read(), "Filer") {
                    button { class: "desktop-app", onclick: move |_| launch(AppType::FileExplorer),
                        span { class: "desktop-app-icon", "F" } span { "Filer" }
                    }
                }
                if app_matches(&app_filter.read(), "Editor") {
                    button { class: "desktop-app", onclick: move |_| launch(AppType::TextEditor),
                        span { class: "desktop-app-icon", "T" } span { "Editor" }
                    }
                }
                if app_matches(&app_filter.read(), "Terminal") {
                    button { class: "desktop-app", onclick: move |_| launch(AppType::Terminal),
                        span { class: "desktop-app-icon", ">_" } span { "Terminal" }
                    }
                }
                if app_matches(&app_filter.read(), "Innstillinger") {
                    button { class: "desktop-app", onclick: move |_| launch(AppType::ThemeManager),
                        span { class: "desktop-app-icon", "I" } span { "Innstillinger" }
                    }
                }
                if app_matches(&app_filter.read(), "Notater") {
                    button { class: "desktop-app", onclick: move |_| launch(AppType::Notes),
                        span { class: "desktop-app-icon", "N" } span { "Notater" }
                    }
                }
                if app_matches(&app_filter.read(), "Oppgaver") {
                    button { class: "desktop-app", onclick: move |_| launch(AppType::Tasks),
                        span { class: "desktop-app-icon", "✓" } span { "Oppgaver" }
                    }
                }
                if app_matches(&app_filter.read(), "Spill") {
                    button { class: "desktop-app", onclick: move |_| launch(AppType::Games),
                        span { class: "desktop-app-icon", "▶" } span { "Spill" }
                    }
                }
            }
            nav { class: "desktop-taskbar", aria_label: "Åpne vinduer",
                for window in windows.read().iter().filter(|window| !window.closing).cloned() {
                    {
                        let task_class = if window.minimized {
                            "window-task-button is-minimized"
                        } else {
                            "window-task-button"
                        };
                        let id = window.id;
                        rsx! {
                            button {
                                key: "task-{id}",
                                class: "{task_class}",
                                aria_label: "Vis {window.app_type.title()}",
                                aria_pressed: "{!window.minimized}",
                                onclick: move |_| {
                                    if let Some(item) = windows.write().iter_mut().find(|item| item.id == id) {
                                        item.minimized = false;
                                    }
                                    bring_to_front(id);
                                    notice.set(match save_windows(&windows.read()) {
                                        Ok(()) => format!("{} gjenopprettet.", window.app_type.title()),
                                        Err(error) => format!("Vinduet er gjenopprettet, men kunne ikke lagres: {error}"),
                                    });
                                },
                                "{window.app_type.title()}"
                            }
                        }
                    }
                }
            }
            for window in windows.read().iter().filter(|window| !window.minimized).cloned() {
                WindowComponent {
                    key: "{window.id}",
                    window,
                    accent: accent.read().clone(),
                    wallpaper: wallpaper.read().clone(),
                    font_size: font_size.read().clone(),
                    on_settings: move |(key, value)| {
                        let result = match key.as_str() {
                            "accent" => {
                                accent.set(value.clone());
                                save_value("mats-os-accent", &value)
                            }
                            "wallpaper" => {
                                wallpaper.set(value.clone());
                                save_value("mats-os-wallpaper", &value)
                            }
                            "font_size" => {
                                font_size.set(value.clone());
                                save_value("mats-os-font-size", &value)
                            }
                            _ => Err("Ukjent innstilling.".to_string()),
                        };
                        notice.set(match result {
                            Ok(()) => "Innstillingene er lagret.".to_string(),
                            Err(error) => format!("Innstillingen ble brukt, men kunne ikke lagres: {error}"),
                        });
                    },
                    on_focus: move |id| bring_to_front(id),
                    on_minimize: move |id| {
                        if let Some(window) = windows.write().iter_mut().find(|window| window.id == id) {
                            window.minimized = true;
                        }
                        interaction.set(None);
                        notice.set(match save_windows(&windows.read()) {
                            Ok(()) => "Vinduet er minimert.".to_string(),
                            Err(error) => format!("Kunne ikke lagre vinduet: {error}"),
                        });
                    },
                    on_close_start: move |id| {
                        if let Some(window) = windows.write().iter_mut().find(|window| window.id == id) {
                            window.closing = true;
                        }
                        interaction.set(None);
                    },
                    on_close_finish: move |id| {
                        windows.write().retain(|item| item.id != id);
                        notice.set(match save_windows(&windows.read()) {
                            Ok(()) => "Vinduet er lukket.".to_string(),
                            Err(error) => format!("Vinduet er lukket, men arbeidsområdet kunne ikke lagres: {error}"),
                        });
                    },
                    on_toggle_maximize: move |id| toggle_maximize(id),
                    on_drag_start: move |(id, mx, my)| {
                        if let Some(w) = windows.read().iter().find(|w| w.id == id) {
                            interaction.set(Some(Interaction::Drag {
                                id,
                                offset_x: mx - w.x,
                                offset_y: my - w.y,
                            }));
                        }
                    },
                    on_resize_start: move |(id, dir, mx, my)| {
                        if let Some(w) = windows.read().iter().find(|w| w.id == id) {
                            interaction.set(Some(Interaction::Resize {
                                id,
                                dir,
                                start_mouse_x: mx,
                                start_mouse_y: my,
                                start_x: w.x,
                                start_y: w.y,
                                start_w: w.w,
                                start_h: w.h,
                            }));
                        }
                    },
                }
            }
        }
    }
}

#[wasm_bindgen]
pub fn start_desktop() {
    dioxus::launch(App);
}

