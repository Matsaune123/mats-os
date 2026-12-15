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
    let mut windows = use_signal::<Vec<Window>>(|| vec![]);
    let mut show_desktop = use_signal(|| false);

    let mut launch_app = move |app: AppType| {
        let title = match app {
            AppType::Calculator => "Kalkulator",
            AppType::SystemMonitor => "Systemmonitor",
            AppType::FileExplorer => "Filutforsker",
        };
        let len = windows.read().len();
        windows.write().push(Window {
            id: Uuid::new_v4(),
            app_type: app,
            title: title.into(),
            x: 100.0 + (len as f64 * 30.0),
            y: 100.0 + (len as f64 * 30.0),
        });
        show_desktop.set(true);
    };

    if !*show_desktop.read() {
        rsx! { Portal { on_launch: move |app| launch_app(app) } }
    } else {
        rsx! {
            style { "
                body {{ margin:0; font-family:sans-serif; overflow:hidden; background: #0f172a; }}
                .desktop {{ width:100vw; height:100vh; position:relative; background: url('https://images.unsplash.com/photo-1441974231531-c6227db76b6e?q=80&w=2560&auto=format&fit=crop') no-repeat center center; background-size: cover; }}
                .window {{ position:absolute; background:rgba(255, 255, 255, 0.9); border-radius: 8px; box-shadow: 0 10px 25px rgba(0,0,0,0.3); width:400px; height:300px; overflow:hidden; border: 1px solid rgba(255,255,255,0.2); backdrop-filter: blur(5px); }}
                .title-bar {{ background:rgba(240, 240, 240, 0.8); cursor:move; padding:10px 15px; display:flex; justify-content:space-between; align-items:center; border-bottom: 1px solid #ddd; font-weight: 600; font-size: 0.9rem; }}
                .taskbar {{ position:absolute; bottom:0; width:100%; background:rgba(15, 23, 42, 0.8); backdrop-filter: blur(10px); padding:8px; display:flex; gap:10px; border-top: 1px solid rgba(255,255,255,0.1); justify-content: center; }}
                .task-btn {{ background: rgba(255,255,255,0.1); color: white; border: 1px solid rgba(255,255,255,0.2); padding: 5px 15px; border-radius: 4px; cursor: pointer; transition: 0.2s; }}
                .task-btn:hover {{ background: rgba(255,255,255,0.2); }}
            " }

            div { class: "desktop",




                for (idx, id) in windows.read().iter().map(|w| w.id).collect::<Vec<_>>().into_iter().enumerate() {
                            WindowComponent {
                                key: "{id}",
                                win: windows.read()[idx].clone(),
                        on_close: move |_| { windows.write().remove(idx); },
                        on_drag: move |new_pos: (f64, f64)| {
                            let mut w = windows.write();
                            w[idx].x = new_pos.0;
                            w[idx].y = new_pos.1;
                        }
                    }
                }


                div { class: "taskbar",
                    button { class: "task-btn", onclick: move |_| show_desktop.set(false), "PORTAL" }
                    button { class: "task-btn", onclick: move |_| launch_app(AppType::Calculator), "KALKULATOR" }
                    button { class: "task-btn", onclick: move |_| launch_app(AppType::FileExplorer), "FILER" }
                    button { class: "task-btn", onclick: move |_| launch_app(AppType::SystemMonitor), "MONITOR" }
                }
            }
        }
    }
}

#[wasm_bindgen]
pub fn start_desktop() {
    dioxus::launch(App);
}