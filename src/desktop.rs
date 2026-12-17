use dioxus::prelude::*;
use wasm_bindgen::prelude::*;

const DESKTOP_CSS: &str = r#"
    * { box-sizing: border-box; }
    body { margin: 0; overflow: hidden; }
    .desktop {
        position: relative;
        width: 100vw;
        height: 100vh;
        overflow: hidden;
        color: #f8fafc;
        background: radial-gradient(circle at top, #1e293b 0, #0f172a 70%);
        font-family: "Segoe UI", Roboto, sans-serif;
    }
    .desktop-menubar {
        height: 38px;
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 0 14px;
        background: rgba(15, 23, 42, 0.92);
        border-bottom: 1px solid #334155;
        font-weight: 700;
    }
    .desktop-icons {
        position: absolute;
        top: 58px;
        left: 18px;
        display: grid;
        gap: 14px;
    }
    .desktop-app {
        width: 84px;
        border: 0;
        border-radius: 10px;
        background: transparent;
        color: #e2e8f0;
        cursor: pointer;
        padding: 8px 4px;
        text-align: center;
    }
    .desktop-app:hover { background: rgba(148, 163, 184, 0.14); }
    .desktop-app-icon {
        display: block;
        margin: 0 auto 5px;
        width: 44px;
        height: 44px;
        border-radius: 10px;
        background: #2563eb;
        line-height: 44px;
        font-size: 22px;
    }
    .desktop-window {
        position: absolute;
        width: min(520px, calc(100vw - 40px));
        height: 300px;
        overflow: hidden;
        border: 1px solid #475569;
        border-radius: 10px;
        background: #f8fafc;
        color: #1e293b;
        box-shadow: 0 18px 50px rgba(0, 0, 0, 0.45);
        z-index: 10;
    }
    .window-titlebar {
        height: 38px;
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 0 10px 0 12px;
        background: #e2e8f0;
        border-bottom: 1px solid #cbd5e1;
        cursor: move;
        user-select: none;
    }
    .window-close {
        width: 12px;
        height: 12px;
        border: 0;
        border-radius: 50%;
        background: #ef4444;
        cursor: pointer;
    }
    .window-content { padding: 18px; }
"#;

#[derive(Clone, Copy, PartialEq)]
enum AppType {
    Calculator,
    SystemMonitor,
    FileExplorer,
}

impl AppType {
    fn title(self) -> &'static str {
        match self {
            Self::Calculator => "Kalkulator",
            Self::SystemMonitor => "Systemstatus",
            Self::FileExplorer => "Filutforsker",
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
fn WindowComponent(
    window: DesktopWindow,
    on_close: EventHandler<usize>,
    on_drag_start: EventHandler<(usize, f64, f64)>,
) -> Element {
    rsx! {
        div {
            class: "desktop-window",
            style: "left: {window.x}px; top: {window.y}px;",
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
                        h2 { "Kalkulator" }
                        p { "Denne appen er klar for kalkulatorlogikk." }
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
                        window.y = (point.y as f64 - offset_y).max(38.0);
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
