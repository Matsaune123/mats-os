use dioxus::prelude::*;
use wasm_bindgen::prelude::*;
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
        font-size: 13px;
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
pub fn ThemeManager() -> Element {
    rsx! {
                        div { class: "theme-manager",
                            h2 { "Innstillinger" }
                            p { "Velg aksentfarge:" }
                            div {
                                button { class: "color-swatch", style: "background: #00ff66;", onclick: move |_| {
                    if let Some(window) = web_sys::window() {
                        if let Some(document) = window.document() {
                            if let Some(root) = document.document_element() {
                                let _ = root.set_attribute("style", "--accent-color: #00ff66; --desktop-accent: #00ff66;");
                            }
                        }
                    }
                                }}
                                button { class: "color-swatch", style: "background: #0000ff;", onclick: move |_| {
                    if let Some(window) = web_sys::window() {
                        if let Some(document) = window.document() {
                            if let Some(root) = document.document_element() {
                                let _ = root.set_attribute("style", "--accent-color: #0000ff; --desktop-accent: #0000ff;");
                            }
                        }
                }
                }}
        }
    }
}
}

#[component]
fn WindowComponent(
    window: DesktopWindow,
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
                    AppType::SystemMonitor => rsx! {
                        h2 { "Systemstatus" }
                        p { "MATS-OS kjører som en nettleserbasert Rust/WASM-app." }
                        p { "Backend-status er ikke kontrollert fra denne appen." }
                        p { "Oppetid og ressursmålinger er ikke tilgjengelige." }
                    },
                    AppType::FileExplorer => rsx! {
                        h2 { "Filutforsker" }
                        p { "Filutforskeren er ikke tilgjengelig ennå." }
                        p { "Denne appen kan ikke åpne filer fra enheten eller serveren." }
                    },
                    AppType::TextEditor => rsx! { TextEditor {} },
                    AppType::Terminal => rsx! { Terminal {} },
                    AppType::ThemeManager => rsx! { ThemeManager {} },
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
    let mut windows = use_signal(Vec::<DesktopWindow>::new);
    let mut next_id = use_signal(|| 1usize);
    let mut next_z = use_signal(|| 10usize);
    let mut interaction = use_signal(|| None::<Interaction>);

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
    };

    let mut launch = move |app_type: AppType| {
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
    };

    rsx! {
        style { "{DESKTOP_CSS}" }
        div { class: "desktop",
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
            onpointerup: move |_| interaction.set(None),
            onpointercancel: move |_| interaction.set(None),
            onmouseleave: move |_| interaction.set(None),
            header { class: "desktop-menubar",
                span { "MATS-OS" }
                span { "V2.0 // Rust" }
                a { class: "desktop-exit", href: "/", "Exit desktop" }
            }
            nav { class: "desktop-icons", aria_label: "Program",
                button {
                    class: "desktop-app",
                    onclick: move |_| launch(AppType::Calculator),
                    span { class: "desktop-app-icon", "1" }
                    span { "Kalkulator" }
                }
                button {
                    class: "desktop-app",
                    onclick: move |_| launch(AppType::SystemMonitor),
                    span { class: "desktop-app-icon", "S" }
                    span { "System" }
                }
                button {
                    class: "desktop-app",
                    onclick: move |_| launch(AppType::FileExplorer),
                    span { class: "desktop-app-icon", "F" }
                    span { "Filer" }
                }
                button {
                    class: "desktop-app",
                    onclick: move |_| launch(AppType::TextEditor),
                    span { class: "desktop-app-icon", "T" }
                    span { "Editor" }
                }
                button {
                    class: "desktop-app",
                    onclick: move |_| launch(AppType::Terminal),
                    span { class: "desktop-app-icon", ">_" }
                    span { "Terminal" }
                }
                button {
                    class: "desktop-app",
                    onclick: move |_| launch(AppType::ThemeManager),
                    span { class: "desktop-app-icon", "I" }
                    span { "Innstillinger" }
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
                    on_focus: move |id| bring_to_front(id),
                    on_minimize: move |id| {
                        if let Some(window) = windows.write().iter_mut().find(|window| window.id == id) {
                            window.minimized = true;
                        }
                        interaction.set(None);
                    },
                    on_close_start: move |id| {
                        if let Some(window) = windows.write().iter_mut().find(|window| window.id == id) {
                            window.closing = true;
                        }
                        interaction.set(None);
                    },
                    on_close_finish: move |id| {
                        windows.write().retain(|item| item.id != id);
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

