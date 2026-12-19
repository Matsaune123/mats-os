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
    .terminal-output { flex: 1; overflow_y: auto; background: #000; color: #0f0; padding: 10px; }
    .terminal-input { background: #000; color: #0f0; border: none; outline: none; padding: 5px; }

    .editor-container { display: flex; flex-direction: column; height: 100%; }
    .editor-toolbar { padding: 5px; border-bottom: 1px solid var(--desktop-border); }
    .editor-layout { display: flex; flex: 1; gap: 5px; }
    .editor-textarea, .editor-preview { flex: 1; padding: 10px; background: #0a0e17; color: white; border: 1px solid var(--desktop-border); }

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
        z-index: 20;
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
    .desktop-menubar span:last-child {
        color: var(--desktop-text-dim);
        font-size: 11px;
    }
    .desktop-icons {
        position: absolute;
        top: 66px;
        left: 16px;
        display: flex;
        flex-direction: column;
        gap: 8px;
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
        left: clamp(10px, var(--window-x), calc(100vw - 540px - 10px));
        top: clamp(56px, var(--window-y), calc(100vh - 340px));
        width: min(540px, calc(100vw - 32px));
        min-height: 300px;
        overflow: hidden;
        border: 1px solid var(--desktop-accent);
        border-radius: 6px;
        background: var(--desktop-surface);
        color: var(--desktop-text);
        box-shadow: 0 0 24px rgba(0, 255, 102, 0.12), 0 18px 50px rgba(0, 0, 0, 0.55);
        z-index: 10;
    }
    .window-titlebar {
        min-height: 42px;
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 0 13px;
        background: var(--desktop-accent);
        color: var(--desktop-bg);
        border-bottom: 1px solid var(--desktop-accent-dark);
        cursor: move;
        user-select: none;
        font-size: 12px;
        font-weight: bold;
        letter-spacing: 0.5px;
    }
    .window-close {
        position: relative;
        width: 22px;
        height: 22px;
        border: 1px solid rgba(10, 14, 23, 0.45);
        border-radius: 4px;
        background: transparent;
        color: var(--desktop-bg);
        cursor: pointer;
    }
    .window-close::before,
    .window-close::after {
        content: "";
        position: absolute;
        top: 9px;
        left: 5px;
        width: 10px;
        height: 2px;
        background: currentColor;
        transform: rotate(45deg);
    }
    .window-close::after {
        transform: rotate(-45deg);
    }
    .window-close:hover {
        background: var(--desktop-bg);
        color: var(--desktop-accent);
    }
    .window-close:focus-visible {
        outline: 2px solid var(--desktop-bg);
        outline-offset: 2px;
    }
    .window-content {
        padding: 22px;
        font-size: 13px;
        line-height: 1.6;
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
    @media (max-width: 640px), (max-height: 480px) {
        .desktop-menubar {
            padding: 0 12px;
        }
        .desktop-icons {
            top: auto;
            right: 10px;
            bottom: 12px;
            left: 10px;
            flex-direction: row;
            justify-content: center;
            gap: 4px;
            padding: 6px;
            border: 1px solid rgba(0, 255, 102, 0.3);
            border-radius: 6px;
            background: rgba(17, 24, 39, 0.94);
        }
        .desktop-app {
            width: min(92px, 30vw);
            min-height: 76px;
            padding: 7px 3px;
        }
        .desktop-window {
            top: 56px;
            right: 10px;
            bottom: 10px;
            left: 10px;
            display: flex;
            width: auto;
            min-height: 0;
            flex-direction: column;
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
"#;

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

#[derive(Clone, PartialEq)]
struct DesktopWindow {
    id: usize,
    app_type: AppType,
    x: f64,
    y: f64,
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
    on_close: EventHandler<usize>,
    on_drag_start: EventHandler<(usize, f64, f64)>,
) -> Element {
    let mut input = use_signal(|| String::new());
    rsx! {
        div {
            class: "desktop-window",
            style: "--window-x: {window.x}px; --window-y: {window.y}px;",
            div {
                class: "window-titlebar",
                onmousedown: move |event| {
                    let point = event.data.client_coordinates();
                    on_drag_start.call((
                        window.id,
                        point.x as f64 - window.x,
                        point.y as f64 - window.y,
                    ));
                },
                span { "{window.app_type.title()}" }
                button {
                    class: "window-close",
                    aria_label: "Lukk vindu",
                    onclick: move |_| on_close.call(window.id),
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
                        p { "Rust/Dioxus WebAssembly" }
                        p { "Aktivt backend: Actix-Web" }
                    },
                    AppType::FileExplorer => rsx! {
                        h2 { "Filutforsker" }
                        p { "Virtuelle filer kommer her." }
                    },
                    AppType::TextEditor => rsx! { TextEditor {} },
                    AppType::Terminal => rsx! { Terminal {} },
                    AppType::ThemeManager => rsx! { ThemeManager {} },
}
            }
        }
    }
}

#[component]
pub fn App() -> Element {
    let mut windows = use_signal(Vec::<DesktopWindow>::new);
    let mut next_id = use_signal(|| 1usize);
    let mut dragging = use_signal(|| None::<(usize, f64, f64)>);

    let mut launch = move |app_type: AppType| {
        let id = *next_id.read();
        next_id += 1;
        let offset = ((id - 1) % 5) as f64 * 32.0;
        windows.write().push(DesktopWindow {
            id,
            app_type,
            x: 170.0 + offset,
            y: 90.0 + offset,
        });
    };

    rsx! {
        style { "{DESKTOP_CSS}" }
        div { class: "desktop",
            onmousemove: move |event| {
                if let Some((id, offset_x, offset_y)) = *dragging.read() {
                    let point = event.data.client_coordinates();
                    if let Some(window) =
                        windows.write().iter_mut().find(|window| window.id == id)
                    {
                        window.x = (point.x as f64 - offset_x).max(0.0);
                        window.y = (point.y as f64 - offset_y).max(46.0);
                    }
                }
            },
            onmouseup: move |_| dragging.set(None),
            onmouseleave: move |_| dragging.set(None),
            header { class: "desktop-menubar",
                span { "MATS-OS" }
                span { "V2.0 // Rust" }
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
            for window in windows.read().iter().cloned() {
                WindowComponent {
                    window,
                    on_close: move |id| {
                        windows.write().retain(|item| item.id != id);
                    },
                    on_drag_start: move |drag| dragging.set(Some(drag)),
                }
            }
        }
    }
}

#[wasm_bindgen]
pub fn start_desktop() {
    dioxus::launch(App);
}

