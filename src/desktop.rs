use dioxus::prelude::*;
use wasm_bindgen::prelude::*;
use crate::editor::TextEditor;
use crate::terminal::Terminal;

mod apps;
mod persistence;

use apps::{app_for_query, app_matches, FileExplorer, GameHub, NotesApp, SystemMonitor, TasksApp, ThemeManager};
use persistence::{load_setting, read_saved, restore_windows, save_value, save_windows};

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
        --desktop-accent-dark: var(--accent-dark, #00cc55);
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
            linear-gradient(rgba(var(--accent-rgb), 0.035) 1px, transparent 1px),
            linear-gradient(90deg, rgba(var(--accent-rgb), 0.035) 1px, transparent 1px),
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
        box-shadow: 0 4px 18px rgba(var(--accent-rgb), var(--accent-glow-alpha));
        font-size: 13px;
        font-weight: bold;
        letter-spacing: 1px;
    }
    .desktop-menubar span:first-child {
        text-shadow: 0 0 10px rgba(var(--accent-rgb), var(--accent-glow-alpha));
    }
    .desktop-menubar span:nth-child(2) {
        color: var(--desktop-text-dim);
        font-size: 11px;
    }
    .desktop-window-actions {
        display: flex;
        flex-shrink: 0;
        gap: 5px;
        align-items: center;
        margin-left: 8px;
    }
    .desktop-window-action {
        width: 28px;
        height: 28px;
        padding: 0;
        border: 1px solid var(--desktop-border);
        border-radius: 4px;
        background: transparent;
        color: var(--desktop-text);
        font: 700 15px/1 "Courier New", monospace;
    }
    .desktop-window-action:hover,
    .desktop-window-action:focus-visible {
        border-color: var(--desktop-accent);
        color: var(--desktop-accent);
        outline: none;
        box-shadow: 0 0 10px rgba(var(--accent-rgb), var(--accent-glow-alpha));
    }
    .desktop-launcher-hint {
        margin: 0 0 6px 2px;
        color: var(--desktop-text-dim);
        font-size: 10px;
    }
    .setup-overlay {
        position: absolute;
        z-index: 2147483646;
        inset: 46px 0 50px;
        display: grid;
        place-items: center;
        padding: 24px;
        background: rgba(6, 11, 16, 0.82);
        backdrop-filter: blur(14px);
    }
    .setup-card {
        width: min(620px, 100%);
        max-height: calc(100dvh - 140px);
        overflow-y: auto;
        padding: 28px;
        border: 1px solid var(--desktop-accent);
        border-radius: 10px;
        background: var(--desktop-surface);
        box-shadow: 0 18px 70px rgba(0, 0, 0, 0.58), 0 0 32px rgba(var(--accent-rgb), var(--accent-glow-alpha));
    }
    .setup-eyebrow {
        margin: 0 0 8px;
        color: var(--desktop-accent);
        font-size: 11px;
        letter-spacing: 0.16em;
        text-transform: uppercase;
    }
    .setup-card h1 {
        margin: 0 0 10px;
        color: var(--desktop-text);
        font-size: clamp(24px, 5vw, 38px);
    }
    .setup-card p {
        color: var(--desktop-text-dim);
    }
    .setup-progress {
        display: grid;
        grid-template-columns: repeat(4, 1fr);
        gap: 6px;
        margin: 18px 0 22px;
    }
    .setup-progress i {
        height: 4px;
        border-radius: 4px;
        background: var(--desktop-border);
    }
    .setup-progress i.is-active {
        background: var(--desktop-accent);
        box-shadow: 0 0 10px rgba(var(--accent-rgb), var(--accent-glow-alpha));
    }
    .setup-options {
        display: flex;
        flex-wrap: wrap;
        gap: 8px;
    }
    .setup-option {
        min-height: 42px;
        padding: 9px 12px;
        border: 1px solid var(--desktop-border);
        border-radius: 6px;
        background: var(--desktop-surface);
        color: var(--desktop-text);
    }
    .setup-option:hover,
    .setup-option:focus-visible,
    .setup-option.is-selected {
        border-color: var(--desktop-accent);
        color: var(--desktop-accent);
        box-shadow: 0 0 12px rgba(var(--accent-rgb), var(--accent-glow-alpha));
        outline: none;
    }
    .setup-color {
        width: 44px;
        height: 44px;
        min-height: 44px;
        padding: 0;
        border-radius: 50%;
    }
    .setup-actions {
        display: flex;
        justify-content: space-between;
        gap: 10px;
        margin-top: 24px;
    }
    .setup-actions button {
        min-height: 40px;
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
        background: rgba(var(--accent-rgb), 0.07);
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
    .window-task-button.is-active {
        border-color: var(--desktop-accent);
        background: rgba(var(--accent-rgb), 0.16);
        color: var(--desktop-accent);
        box-shadow: inset 0 -2px var(--desktop-accent), 0 0 12px rgba(var(--accent-rgb), var(--accent-glow-alpha));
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
        background: rgba(var(--accent-rgb), 0.08);
        border-color: rgba(var(--accent-rgb), 0.35);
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
        background: rgba(var(--accent-rgb), 0.09);
        color: var(--desktop-accent);
        box-shadow: inset 0 0 14px rgba(var(--accent-rgb), 0.06), 0 0 12px rgba(var(--accent-rgb), var(--accent-glow-alpha));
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
        box-shadow: 0 0 24px rgba(var(--accent-rgb), var(--accent-glow-alpha)), 0 18px 50px rgba(0, 0, 0, 0.55);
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
        text-shadow: 0 0 10px rgba(var(--accent-rgb), var(--accent-glow-alpha));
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
            border: 1px solid rgba(var(--accent-rgb), 0.3);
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
        background: var(--desktop-accent);
        color: #0a0e17;
    }
    .calc-btn-op:hover {
        background: var(--desktop-accent-dark);
    }
    .desktop.wallpaper-dusk {
        --desktop-bg: #17111c;
        background-image: radial-gradient(ellipse at 70% 20%, #35243c, #17111c 68%);
    }
    .desktop.wallpaper-ocean {
        --desktop-bg: #0b1722;
        background-image: radial-gradient(ellipse at 70% 20%, #163c52, #0b1722 68%);
    }
    .desktop.wallpaper-plain {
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

fn accent_rgb(accent: &str) -> &'static str {
    match accent {
        "#62cfff" => "98, 207, 255",
        "#ff79c6" => "255, 121, 198",
        "#ffc857" => "255, 200, 87",
        _ => "0, 255, 102",
    }
}

fn accent_dark(accent: &str) -> &'static str {
    match accent {
        "#62cfff" => "#3295bc",
        "#ff79c6" => "#b94e87",
        "#ffc857" => "#b88727",
        _ => "#00cc55",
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
fn WindowComponent(
    window: DesktopWindow,
    accent: String,
    wallpaper: String,
    font_size: String,
    glow: String,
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
                            glow: glow.clone(),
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
    let (glow_value, glow_error) = load_setting("mats-os-glow", "0.18", &["0.02", "0.18", "0.38"]);
    let initial_error = restore_error
        .or(accent_error)
        .or(wallpaper_error)
        .or(font_size_error)
        .or(glow_error);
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
    let mut glow = use_signal(|| glow_value);
    let mut app_filter = use_signal(String::new);
    let setup_complete = read_saved("mats-os-setup-complete")
        .ok()
        .flatten()
        .as_deref()
        == Some("1");
    let mut setup_step = use_signal(|| if setup_complete { None } else { Some(0usize) });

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
        drop(wins);
        notice.set(match save_windows(&windows.read()) {
            Ok(()) => "Vinduets størrelse er lagret.".to_string(),
            Err(error) => format!("Kunne ikke lagre vinduet: {error}"),
        });
    };

    let mut launch = move |app_type: AppType| {
        let existing_id = {
            let mut wins = windows.write();
            if let Some(existing) = wins
                .iter_mut()
                .find(|window| window.app_type == app_type && !window.closing)
            {
                existing.minimized = false;
                let z = *next_z.read() + 1;
                next_z.set(z);
                existing.z = z;
                Some(existing.id)
            } else {
                None
            }
        };
        if existing_id.is_some() {
            notice.set(match save_windows(&windows.read()) {
                Ok(()) => format!("{} er aktiv.", app_type.title()),
                Err(error) => format!("{} er aktiv, men arbeidsområdet kunne ikke lagres: {error}", app_type.title()),
            });
            return;
        }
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

    let accent_color = accent.read().clone();
    let accent_rgb_value = accent_rgb(&accent_color);
    let accent_dark_value = accent_dark(&accent_color);
    let accent_glow_value = glow.read().clone();
    let active_window_id = windows
        .read()
        .iter()
        .filter(|window| !window.closing && !window.minimized)
        .max_by_key(|window| window.z)
        .map(|window| window.id);

    rsx! {
        style { "{DESKTOP_CSS}" }
        div {
            class: "desktop wallpaper-{wallpaper}",
            style: "--accent-color: {accent_color}; --accent-rgb: {accent_rgb_value}; --accent-dark: {accent_dark_value}; --accent-glow-alpha: {accent_glow_value}; --desktop-font-size: {font_size};",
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
            if let Some(step) = *setup_step.read() {
                div { class: "setup-overlay", role: "dialog", aria_modal: "true", aria_label: "Førstegangsoppsett",
                    div { class: "setup-card",
                        p { class: "setup-eyebrow", "MATS-OS // Førstegangsoppsett" }
                        div { class: "setup-progress", aria_label: "Oppsett fremdrift",
                            i { class: "is-active" }
                            i { class: if step >= 1 { "is-active" } else { "" } }
                            i { class: if step >= 2 { "is-active" } else { "" } }
                            i { class: if step >= 3 { "is-active" } else { "" } }
                        }
                        match step {
                            0 => rsx! {
                                h1 { "Velkommen til MATS-OS" }
                                p { "Sett opp skrivebordet på et øyeblikk. Du kan endre alt senere i Innstillinger." }
                                div { class: "setup-actions",
                                    button {
                                        class: "desktop-action",
                                        onclick: move |_| {
                                            let _ = save_value("mats-os-setup-complete", "1");
                                            setup_step.set(None);
                                        },
                                        "Hopp over"
                                    }
                                    button {
                                        class: "desktop-action",
                                        onclick: move |_| setup_step.set(Some(1)),
                                        "Kom i gang"
                                    }
                                }
                            },
                            1 => rsx! {
                                h1 { "Velg en aksentfarge" }
                                p { "Fargen brukes på faner, vinduer, tekst og glow." }
                                div { class: "setup-options",
                                    for color in ["#00ff66", "#62cfff", "#ff79c6", "#ffc857"] {
                                        button {
                                            class: if accent.read().as_str() == color { "setup-option setup-color is-selected" } else { "setup-option setup-color" },
                                            style: "background: {color};",
                                            aria_label: "Velg aksentfarge {color}",
                                            onclick: move |_| {
                                                accent.set(color.to_string());
                                                let _ = save_value("mats-os-accent", color);
                                            },
                                        }
                                    }
                                }
                                div { class: "setup-actions",
                                    button { class: "desktop-action", onclick: move |_| setup_step.set(Some(0)), "Tilbake" }
                                    button { class: "desktop-action", onclick: move |_| setup_step.set(Some(2)), "Neste" }
                                }
                            },
                            2 => rsx! {
                                h1 { "Velg bakgrunn" }
                                p { "Velg stil som passer arbeidsområdet ditt." }
                                div { class: "setup-options",
                                    for (value, label) in [("default", "Terminal"), ("dusk", "Skumring"), ("ocean", "Hav"), ("plain", "Enkel")] {
                                        button {
                                            class: if wallpaper.read().as_str() == value { "setup-option is-selected" } else { "setup-option" },
                                            onclick: move |_| {
                                                wallpaper.set(value.to_string());
                                                let _ = save_value("mats-os-wallpaper", value);
                                            },
                                            "{label}"
                                        }
                                    }
                                }
                                div { class: "setup-actions",
                                    button { class: "desktop-action", onclick: move |_| setup_step.set(Some(1)), "Tilbake" }
                                    button { class: "desktop-action", onclick: move |_| setup_step.set(Some(3)), "Neste" }
                                }
                            },
                            _ => rsx! {
                                h1 { "Tilpass lesbarhet" }
                                p { "Velg tekststørrelse og hvor sterkt glow-effekten skal være." }
                                div { class: "setup-options",
                                    for (value, label) in [("12px", "Liten tekst"), ("14px", "Normal tekst"), ("16px", "Stor tekst")] {
                                        button {
                                            class: if font_size.read().as_str() == value { "setup-option is-selected" } else { "setup-option" },
                                            onclick: move |_| {
                                                font_size.set(value.to_string());
                                                let _ = save_value("mats-os-font-size", value);
                                            },
                                            "{label}"
                                        }
                                    }
                                }
                                div { class: "setup-options",
                                    for (value, label) in [("0.02", "Glow av"), ("0.18", "Normal glow"), ("0.38", "Sterk glow")] {
                                        button {
                                            class: if glow.read().as_str() == value { "setup-option is-selected" } else { "setup-option" },
                                            onclick: move |_| {
                                                glow.set(value.to_string());
                                                let _ = save_value("mats-os-glow", value);
                                            },
                                            "{label}"
                                        }
                                    }
                                }
                                div { class: "setup-actions",
                                    button { class: "desktop-action", onclick: move |_| setup_step.set(Some(2)), "Tilbake" }
                                    button {
                                        class: "desktop-action",
                                        onclick: move |_| {
                                            let _ = save_value("mats-os-setup-complete", "1");
                                            setup_step.set(None);
                                        },
                                        "Fullfør"
                                    }
                                }
                            },
                        }
                    }
                }
            }
            header { class: "desktop-menubar",
                span { "MATS-OS" }
                span { "V2.0 // Rust" }
                span { class: "desktop-status", role: "status", aria_live: "polite", "{notice}" }
                div { class: "desktop-window-actions", aria_label: "Vindusfunksjoner",
                    button {
                        class: "desktop-window-action",
                        aria_label: "Minimer alle vinduer",
                        title: "Minimer alle vinduer",
                        onclick: move |_| {
                            for window in windows.write().iter_mut().filter(|window| !window.closing) {
                                window.minimized = true;
                            }
                            notice.set(match save_windows(&windows.read()) {
                                Ok(()) => "Alle vinduer er minimert.".to_string(),
                                Err(error) => format!("Vinduer er minimert, men arbeidsområdet kunne ikke lagres: {error}"),
                            });
                        },
                        "_"
                    }
                    button {
                        class: "desktop-window-action",
                        aria_label: "Lukk alle vinduer",
                        title: "Lukk alle vinduer",
                        onclick: move |_| {
                            windows.write().clear();
                            notice.set(match save_windows(&windows.read()) {
                                Ok(()) => "Alle vinduer er lukket.".to_string(),
                                Err(error) => format!("Vinduer er lukket, men arbeidsområdet kunne ikke lagres: {error}"),
                            });
                        },
                        "×"
                    }
                }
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
                        if event.key() == Key::Named(NamedKey::Enter) {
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
            nav { class: "desktop-taskbar", aria_label: "Åpne appfaner",
                for window in windows.read().iter().filter(|window| !window.closing).cloned() {
                    {
                        let task_class = if window.minimized {
                            "window-task-button is-minimized"
                        } else if active_window_id == Some(window.id) {
                            "window-task-button is-active"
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
                    glow: glow.read().clone(),
                    on_settings: move |(key, value): (String, String)| {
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
                            "glow" => {
                                glow.set(value.clone());
                                save_value("mats-os-glow", &value)
                            }
                            "setup" => {
                                setup_step.set(Some(0));
                                Ok(())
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

