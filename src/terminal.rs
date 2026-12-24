use dioxus::prelude::*;
use wasm_bindgen::JsCast;

#[component]
pub fn Terminal() -> Element {
    let mut history = use_signal(|| vec![String::from("MATS-SH v0.1\nType 'help' to see commands.")]);
    let mut input = use_signal(|| String::new());

    let mut handle_cmd = move |cmd: String| {
        let mut hist = history.write();
        hist.push(format!("mats@mats-os:~$ {}", cmd));
        let args: Vec<&str> = cmd.split_whitespace().collect();
        match args.get(0).copied().unwrap_or("") {
            "help" => hist.push("Available: help, clear, date, echo, whoami, version".to_string()),
            "clear" => hist.clear(),
            "date" => hist.push(format!("{:?}", chrono::Utc::now())),
            "echo" => hist.push(args[1..].join(" ")),
            "whoami" => hist.push("mats".to_string()),
            "version" => hist.push("MATS-OS 2.0".to_string()),
            "" => {},
            _ => hist.push(format!("Command not found: {}", args[0])),
        }
    };

    rsx! {
        div {
            class: "terminal-container",
            onclick: move |_| {
                if let Some(window) = web_sys::window() {
                    if let Some(document) = window.document() {
                        if let Some(el) = document.query_selector(".terminal-input").ok().flatten() {
                            let _ = el.dyn_into::<web_sys::HtmlElement>().map(|e| e.focus());
                        }
                    }
                }
            },
            div { class: "terminal-output",
                for line in history.read().iter() {
                    pre { "{line}" }
                }
            }
            input {
                class: "terminal-input",
                autofocus: true,
                value: "{input}",
                oninput: move |e| input.set(e.value()),
                onkeydown: move |e| {
                    if e.key().to_string() == "Enter" {
                        handle_cmd(input.read().clone());
                        input.set("".to_string());
                    }
                }
            }
        }
    }
}

