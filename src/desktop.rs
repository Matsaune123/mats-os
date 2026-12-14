use dioxus::prelude::*;
use uuid::Uuid;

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
fn WindowComponent(win: Window, on_close: EventHandler<MouseEvent>, on_drag: EventHandler<(f64, f64)>) -> Element {
    let mut dragging = use_signal(|| false);
    let mut offset = use_signal(|| (0.0, 0.0));

    rsx! {
        div { class: "window", style: "top: {win.y}px; left: {win.x}px;",
            div { class: "title-bar",
                onmousedown: move |e| {
                    dragging.set(true);
                    offset.set((e.client_x() as f64 - win.x, e.client_y() as f64 - win.y));
                },
                onmousemove: move |e| {
                    if *dragging.read() {
                        on_drag.call((e.client_x() as f64 - offset.read().0, e.client_y() as f64 - offset.read().1));
                    }
                },
                onmouseup: move |_| dragging.set(false),
                span { "{win.title}" }
                button { onclick: on_close, "X" }
            }
            div { class: "content", 
                match win.app_type {
                    AppType::Calculator => rsx! { "Her kommer kalkulator-logikk!" },
                    AppType::SystemMonitor => rsx! { "CPU: 5% | RAM: 2GB" },
                    AppType::FileExplorer => rsx! { "Viser filer..." },
                }
            }
        }
    }
}

#[component]
pub fn App() -> Element {
    let mut windows = use_signal::<Vec<Window>>(|| vec![]);

    let launch_app = move |app: AppType| {
        let title = match app {
            AppType::Calculator => "Kalkulator",
            AppType::SystemMonitor => "Systemmonitor",
            AppType::FileExplorer => "Filutforsker",
        };
        windows.write().push(Window {
            id: Uuid::new_v4(),
            app_type: app,
            title: title.into(),
            x: 100.0 + (windows.read().len() as f64 * 20.0),
            y: 100.0 + (windows.read().len() as f64 * 20.0),
        });
    };

    rsx! {
        style { "
            body { margin:0; font-family:sans-serif; overflow:hidden; }
            .desktop { width:100vw; height:100vh; background:#222; }
            .window { position:absolute; background:white; border:1px solid #000; width:300px; height:200px; }
            .title-bar { background:#eee; cursor:move; padding:5px; display:flex; justify-content:space-between; }
            .taskbar { position:absolute; bottom:0; width:100%; background:#333; padding:10px; color:white; }
        " }

        div { class: "desktop",
            for (idx, win) in windows.read().iter().enumerate() {
                WindowComponent {
                    win: win.clone(),
                    on_close: move |_| { windows.write().remove(idx); },
                    on_drag: move |new_pos| {
                        let mut w = windows.write();
                        w[idx].x = new_pos.0;
                        w[idx].y = new_pos.1;
                    }
                }
            }

            div { class: "taskbar",
                button { onclick: move |_| launch_app(AppType::Calculator), "Kalkulator" }
                button { onclick: move |_| launch_app(AppType::SystemMonitor), "Monitor" }
                button { onclick: move |_| launch_app(AppType::FileExplorer), "Filer" }
            }
        }
    }
}
