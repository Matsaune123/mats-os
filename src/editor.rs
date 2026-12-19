use dioxus::prelude::*;
use pulldown_cmark::{Parser};

#[component]
pub fn TextEditor() -> Element {
    let mut text = use_signal(|| String::from("# Velkommen til MATS Editor\n\nStart med å skrive markdown!"));
    let mut split_view = use_signal(|| true);

    let rendered_html = use_memo(move || {
        let text_val = text.read().clone();
        let parser = Parser::new(&text_val);
        let mut html_output = String::new();
        pulldown_cmark::html::push_html(&mut html_output, parser);
        html_output
    });

    rsx! {
        div { class: "editor-container",
            div { class: "editor-toolbar",
                button { onclick: move |_| {
                    let mut s = split_view.write();
                    *s = !*s;
                }, "Split View" }
            }
            div { class: "editor-layout",
                textarea {
                    class: "editor-textarea",
                    value: "{text}",
                    oninput: move |e| text.set(e.value()),
                }
                if *split_view.read() {
                    div { 
                        class: "editor-preview",
                        dangerous_inner_html: "{rendered_html}" 
                    }
                }
            }
        }
    }
}

