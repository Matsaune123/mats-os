use super::{
    viewport_size, AppType, DesktopWindow, MAX_RESTORED_WINDOWS, MENUBAR_HEIGHT, MIN_WINDOW_HEIGHT,
    MIN_WINDOW_WIDTH, TASKBAR_HEIGHT,
};

pub(super) fn storage() -> Result<web_sys::Storage, String> {
    web_sys::window()
        .ok_or_else(|| "Nettleservinduet er ikke tilgjengelig.".to_string())?
        .local_storage()
        .map_err(|_| "Kunne ikke åpne nettleserlagring.".to_string())?
        .ok_or_else(|| "Nettleserlagring er slått av.".to_string())
}

pub(super) fn read_saved(key: &str) -> Result<Option<String>, String> {
    storage()?
        .get_item(key)
        .map_err(|_| "Kunne ikke lese lagrede data.".to_string())
}

pub(super) fn save_value(key: &str, value: &str) -> Result<(), String> {
    storage()?
        .set_item(key, value)
        .map_err(|_| "Lagringen er full eller blokkert av nettleseren.".to_string())
}

pub(super) fn save_user_text(key: &str, value: &str) -> Result<(), String> {
    if value.len() > 131_072 {
        return Err("Teksten er for stor. Maksimal størrelse er 128 KiB.".to_string());
    }
    save_value(key, value)
}

pub(super) fn load_setting(key: &str, default: &str, allowed: &[&str]) -> (String, Option<String>) {
    match read_saved(key) {
        Ok(Some(value)) if allowed.contains(&value.as_str()) => (value, None),
        Ok(_) => (default.to_string(), None),
        Err(error) => (default.to_string(), Some(error)),
    }
}

pub(super) fn restore_windows() -> Result<Vec<DesktopWindow>, String> {
    let Some(saved) = read_saved("mats-os-workspace")? else {
        return Ok(Vec::new());
    };
    let (vw, vh) = viewport_size();
    let mut windows = Vec::new();
    for record in saved.split(';').take(MAX_RESTORED_WINDOWS) {
        let mut fields = record.split(',');
        let (Some(id), Some(app), Some(x), Some(y), Some(w), Some(h), Some(maximized)) = (
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
            fields.next(),
        ) else {
            continue;
        };
        let minimized = fields.next().unwrap_or("0") == "1";
        let (Ok(id), Some(app_type), Ok(x), Ok(y), Ok(w), Ok(h)) = (
            id.parse::<usize>(),
            AppType::from_key(app),
            x.parse::<f64>(),
            y.parse::<f64>(),
            w.parse::<f64>(),
            h.parse::<f64>(),
        ) else {
            continue;
        };
        if ![x, y, w, h].iter().all(|value| value.is_finite()) {
            continue;
        }
        let x = x.clamp(0.0, (vw - MIN_WINDOW_WIDTH).max(0.0));
        let y = y.clamp(MENUBAR_HEIGHT, (vh - MIN_WINDOW_HEIGHT).max(MENUBAR_HEIGHT));
        let w = w.clamp(MIN_WINDOW_WIDTH, (vw - x).max(MIN_WINDOW_WIDTH));
        let h = h.clamp(
            MIN_WINDOW_HEIGHT,
            (vh - y - TASKBAR_HEIGHT).max(MIN_WINDOW_HEIGHT),
        );
        let maximized = maximized == "1";
        windows.push(DesktopWindow {
            id,
            app_type,
            x,
            y,
            w,
            h,
            z: 10 + windows.len(),
            maximized,
            minimized,
            closing: false,
            restore_rect: maximized.then_some((x, y, w, h)),
        });
    }
    Ok(windows)
}

pub(super) fn save_windows(windows: &[DesktopWindow]) -> Result<(), String> {
    let saved = windows
        .iter()
        .filter(|window| !window.closing)
        .take(MAX_RESTORED_WINDOWS)
        .map(|window| {
            format!(
                "{},{},{:.1},{:.1},{:.1},{:.1},{},{}",
                window.id,
                window.app_type.key(),
                window.x,
                window.y,
                window.w,
                window.h,
                if window.maximized { 1 } else { 0 },
                if window.minimized { 1 } else { 0 }
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    save_value("mats-os-workspace", &saved)
}
