use dioxus::prelude::*;
use uuid::Uuid;
use wasm_bindgen::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum AppType { Calculator, SystemMonitor, FileExplorer }

#[derive(Clone, PartialEq)]
struct Window {
    id: Uuid,
    app_type: AppType,
    title: String,
    x: f64,
    y: f64,
}

#[component]
fn Portal(on_launch: EventHandler<AppType>) -> Element {
    rsx! {
        style { "
            .portal-container {{
                display: flex;
                flex-direction: column;
                align-items: center;
                justify-content: center;
                height: 100vh;
                background: linear-gradient(135deg, #0f172a 0%, #1e293b 100%);
                color: #f8fafc;
                font-family: 'Segoe UI', Roboto, Helvetica, Arial, sans-serif;
                text-align: center;
            }}
            .portal-card {{
                background: rgba(30, 41, 59, 0.7);
                padding: 3rem;
                border-radius: 1rem;
                border: 1px solid rgba(255, 255, 255, 0.1);
                box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.5);
                backdrop-filter: blur(10px);
                max-width: 500px;
            }}
            .portal-logo {{
                font-size: 4rem;
                font-weight: 800;
                margin-bottom: 0.5rem;
                letter-spacing: -0.025em;
                background: linear-gradient(to right, #60a5fa, #a855f7);
                -webkit-background-clip: text;
                -webkit-text-fill-color: transparent;
            }}
            .portal-subtitle {{
                color: #94a3b8;
                margin-bottom: 2rem;
                font-size: 1.125rem;
            }}
            .portal-actions {{
                display: grid;
                gap: 1rem;
            }}
            .btn-primary {{
                background: #3b82f6;
                color: white;
                border: none;
                padding: 0.75rem 1.5rem;
                border-radius: 0.5rem;
                font-weight: 600;
                cursor: pointer;
                transition: all 0.2s;
            }}
            .btn-primary:hover {{
                background: #2563eb;
                transform: translateY(-1px);
            }}
            .btn-secondary {{
                background: rgba(255, 255, 255, 0.05);
                color: #e2e8f0;
                text-decoration: none;
                padding: 0.75rem 1.5rem;
                border-radius: 0.5rem;
                font-weight: 500;
                border: 1px solid rgba(255, 255, 255, 0.1);
                transition: all 0.2s;
            }}
            .btn-secondary:hover {{
                background: rgba(255, 255, 255, 0.1);
            }}
        " }
        div { class: "portal-container",
            div { class: "portal-card",
                div { class: "portal-logo", "MATS.OS" }
                p { class: "portal-subtitle", "V2.0 RUST_EDITION" }
                div { class: "portal-actions",
                    button { 
                        class: "btn-primary",
                        onclick: move |_| on_launch.call(AppType::SystemMonitor),
                        "LANSÉR DESKTOP 2.0"
                    }
                    a { class: "btn-secondary", href: "/spillhub.html", "KAOS_HUB (SPILL)" }
                    a { class: "btn-secondary", href: "/blogg.html", "SYSTEM_LOGG (BLOGG)" }
                }
            }
        }
    }
}

#[component]
fn WindowComponent(win: Window, on_close: EventHandler<MouseEvent>, on_drag: EventHandler<(f64, f64)>) -> Element {
    let mut dragging = use_signal(|| false);
    let mut offset = use_signal(|| (0.0, 0.0));

    rsx! {
        div { 
            class: "window", 
            style: "top: {win.y}px; left: {win.x}px; z-index: 100;",
            div { 
                class: "title-bar",
                onmousedown: move |e| {
                    dragging.set(true);
                    offset.set((e.data.client_coordinates().x as f64 - win.x, e.data.client_coordinates().y as f64 - win.y));
                },
                onmousemove: move |e| {
                    if *dragging.read() {
                        on_drag.call((e.data.client_coordinates().x as f64 - offset.read().0, e.data.client_coordinates().y as f64 - offset.read().1));
                    }
                },
                onmouseup: move |_| dragging.set(false),
                onmouseleave: move |_| dragging.set(false),
                span { "{win.title}" }
                button { 
                    style: "background: #ff5f57; border:none; border-radius:50%; width:12px; height:12px; cursor:pointer;",
                    onclick: on_close, 
                    "" 
                }
            }
            div { 
                style: "padding: 15px; color: #333; height: calc(100% - 40px); overflow: auto;",
                match win.app_type {
                    AppType::Calculator => rsx! { "Kalkulator-logikk kommer her..." },
                    AppType::SystemMonitor => rsx! { 
                        h3 { "Systemstatus" }
                        p { "Kjører på Rust/Dioxus (Wasm)" }
                        p { "Backend: Actix-Web" }
                    },
                    AppType::FileExplorer => rsx! { "Viser virtuelle filer..." },
                }
            }
        }
    }
}

#[component]
pub fn App() -> Element {
    rsx! {
        div { style: "background: red; width: 100px; height: 100px;", "TEST RENDER" }
    }
}

fn main() {
    dioxus::launch(App);
}

#[wasm_bindgen]
#[wasm_bindgen]
pub fn start_desktop() {
    dioxus::launch(App);
}