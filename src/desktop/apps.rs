use dioxus::prelude::*;
use wasm_bindgen::{closure::Closure, prelude::*, JsCast};

use super::persistence::{read_saved, save_user_text};
use super::AppType;

pub(super) fn check_api_status<F>(mut on_status: F)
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
    let succeeded = Closure::<dyn FnMut(JsValue)>::new(move |value: JsValue| {
        let message = match value.dyn_into::<web_sys::Response>() {
            Ok(response) if response.ok() => {
                format!("API tilgjengelig (HTTP {}).", response.status())
            }
            Ok(response) => format!("API svarte med HTTP {}.", response.status()),
            Err(_) => "API-et svarte med et uventet svar.".to_string(),
        };
        success_status(message);
    });
    let failed = Closure::<dyn FnMut(JsValue)>::new(move |_| {
        on_status("API-et kunne ikke nås. Sjekk nettforbindelsen og prøv igjen.".to_string());
    });
    let _ = request.then2(&succeeded, &failed);
    succeeded.forget();
    failed.forget();
}

pub(super) fn app_matches(search: &str, label: &str) -> bool {
    search.trim().is_empty() || label.to_lowercase().contains(&search.trim().to_lowercase())
}

pub(super) fn app_for_query(search: &str) -> Option<AppType> {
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
    .find(|(_, labels)| {
        labels
            .split_whitespace()
            .any(|label| label.starts_with(&query))
    })
    .map(|(app, _)| app)
}

#[component]
pub(super) fn NotesApp() -> Element {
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
pub(super) fn TasksApp() -> Element {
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
pub(super) fn SystemMonitor() -> Element {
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
pub(super) fn FileExplorer() -> Element {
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
pub(super) fn GameHub() -> Element {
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

#[component]
pub(super) fn ThemeManager(
    accent: String,
    wallpaper: String,
    font_size: String,
    glow: String,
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
            p { "Glow" }
            div {
                for (value, label) in [("0.02", "Av"), ("0.18", "Normal"), ("0.38", "Sterk")] {
                    button {
                        class: "desktop-action",
                        aria_pressed: "{glow == value}",
                        onclick: move |_| on_change.call(("glow".to_string(), value.to_string())),
                        "{label}"
                    }
                }
            }
            p { "Oppsett" }
            button {
                class: "desktop-action",
                onclick: move |_| on_change.call(("setup".to_string(), "start".to_string())),
                "Vis førstegangsoppsett"
            }
        }
    }
}
