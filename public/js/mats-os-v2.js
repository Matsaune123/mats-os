(() => {
    "use strict";

    const VERSION = "2.0.0";
    const STORAGE_PREFIX = "mats-os-v2:";
    const APP_ID_PATTERN = /^[a-z][a-z0-9-]{0,39}$/;
    const state = {
        active: false,
        booting: false,
        shell: null,
        boot: null,
        desktop: null,
        taskbar: null,
        appMenu: null,
        notificationCenter: null,
        toastStack: null,
        focus: null,
        zIndex: 2,
        nextInstance: 1,
        nextNotification: 1,
        prefs: null,
        backend: { connected: false, checkedAt: null, error: "Not checked" },
        db: null,
        fsMode: "IndexedDB",
        timers: new Set(),
        logs: [],
        eventHistory: [],
        apps: new Map(),
        running: new Map(),
        windows: new Map(),
        listeners: new Map(),
        notifications: [],
        memoryStorage: new Map(),
        sessionStartedAt: Date.now(),
        abort: null
    };

    const $ = (tag, className, text) => {
        const node = document.createElement(tag);
        if (className) node.className = className;
        if (text !== undefined) node.textContent = text;
        return node;
    };

    function log(level, message, detail, publish = true) {
        console.log(`[DEBUG:LOG:${level.toUpperCase()}] ${message}`, detail || "");
        const item = { time: new Date().toISOString(), level, message, detail: detail || null };
        state.logs.push(item);
        if (state.logs.length > 200) state.logs.shift();
        if (level === "error") console.error("[MATS-OS]", message, detail || "");
        else if (level === "warning") console.warn("[MATS-OS]", message, detail || "");
        else console.info("[MATS-OS]", message, detail || "");
        if (publish) emit("diagnostics:log", item);
    }
    function emit(name, payload = {}) {
        if (typeof name !== "string" || !/^[a-z][a-z0-9:_-]{1,79}$/i.test(name)) {
            throw new TypeError("Event names must be non-empty strings.");
        }
        state.eventHistory.push({ time: new Date().toISOString(), name, payload });
        if (state.eventHistory.length > 200) state.eventHistory.shift();
        for (const token of state.listeners.get(name) || []) {
            try {
                token.listener(payload);
            } catch (error) {
                log("error", `Listener for "${name}" failed`, error instanceof Error ? error.message : String(error), false);
            }
        }
    }

    function subscribe(name, listener) {
        if (typeof name !== "string" || !/^[a-z][a-z0-9:_-]{1,79}$/i.test(name)) {
            throw new TypeError("Event names must be non-empty strings.");
        }
        if (typeof listener !== "function") throw new TypeError("Event listener must be a function.");
        if (!state.listeners.has(name)) state.listeners.set(name, new Set());
        const token = { name, listener };
        state.listeners.get(name).add(token);
        return token;
    }

    function unsubscribe(tokenOrName, listener) {
        if (tokenOrName && typeof tokenOrName === "object" && tokenOrName.name) {
            const listeners = state.listeners.get(tokenOrName.name);
            if (!listeners) return false;
            const removed = listeners.delete(tokenOrName);
            if (!listeners.size) state.listeners.delete(tokenOrName.name);
            return removed;
        }
        const listeners = state.listeners.get(tokenOrName);
        if (!listeners) return false;
        let removed = false;
        for (const token of listeners) {
            if (token.listener === listener) removed = listeners.delete(token) || removed;
        }
        if (!listeners.size) state.listeners.delete(tokenOrName);
        return removed;
    }

    const storage = {
        get(key, fallback = null) {
            if (typeof key !== "string" || !key) throw new TypeError("Storage keys must be non-empty strings.");
            const fullKey = STORAGE_PREFIX + key;
            try {
                const raw = localStorage.getItem(fullKey);
                if (raw === null) return state.memoryStorage.has(key) ? state.memoryStorage.get(key) : fallback;
                try {
                    return JSON.parse(raw);
                } catch (error) {
                    localStorage.removeItem(fullKey);
                    log("warning", `Removed invalid stored value for "${key}"`, error.message);
                    return fallback;
                }
            } catch (error) {
                log("warning", "Browser storage is unavailable; using session memory", error.message);
                return state.memoryStorage.has(key) ? state.memoryStorage.get(key) : fallback;
            }
        },
        set(key, value) {
            if (typeof key !== "string" || !key) throw new TypeError("Storage keys must be non-empty strings.");
            const fullKey = STORAGE_PREFIX + key;
            const serialized = JSON.stringify(value);
            if (serialized === undefined) throw new TypeError("Storage values must be JSON-serializable.");
            try {
                localStorage.setItem(fullKey, serialized);
            } catch (error) {
                state.memoryStorage.set(key, value);
                log("warning", "Could not persist browser storage; value is session-only", error.message);
            }
            return value;
        },
        remove(key) {
            state.memoryStorage.delete(key);
            try {
                localStorage.removeItem(STORAGE_PREFIX + key);
            } catch (error) {
                log("warning", "Could not remove browser storage value", error.message);
            }
        },
        clear() {
            state.memoryStorage.clear();
            try {
                for (let index = localStorage.length - 1; index >= 0; index -= 1) {
                    const key = localStorage.key(index);
                    if (key && key.startsWith(STORAGE_PREFIX) && !key.startsWith(`${STORAGE_PREFIX}files:`)) localStorage.removeItem(key);
                }
            } catch (error) {
                log("warning", "Could not clear browser storage", error.message);
            }
        },
        getInfo() {
            let used = 0;
            let available = true;
            try {
                for (let index = 0; index < localStorage.length; index += 1) {
                    const key = localStorage.key(index);
                    if (key && key.startsWith(STORAGE_PREFIX) && !key.startsWith(`${STORAGE_PREFIX}files:`)) {
                        used += key.length + localStorage.getItem(key).length;
                    }
                }
            } catch (_) {
                available = false;
            }
            return { available, preferenceBytes: used * 2, virtualFileStorage: state.fsMode };
        }
    };

    function defaultPreferences() {
        return {
            theme: "dark",
            wallpaper: "forest",
            accent: "#65e69a",
            taskbarPosition: "bottom",
            showClock: true,
            shortcuts: {}
        };
    }

    function loadPreferences() {
        const saved = storage.get("preferences", {});
        const defaults = defaultPreferences();
        state.prefs = {
            ...defaults,
            ...(saved && typeof saved === "object" ? saved : {}),
            shortcuts: saved && saved.shortcuts && typeof saved.shortcuts === "object" ? saved.shortcuts : {}
        };
        if (!["dark", "light"].includes(state.prefs.theme)) state.prefs.theme = "dark";
        if (!["forest", "dusk", "ocean", "plain"].includes(state.prefs.wallpaper)) state.prefs.wallpaper = "forest";
        if (!/^#[0-9a-f]{6}$/i.test(state.prefs.accent)) state.prefs.accent = defaults.accent;
        if (!["top", "bottom"].includes(state.prefs.taskbarPosition)) state.prefs.taskbarPosition = "bottom";
        applyPreferences();
    }

    function savePreferences() {
        storage.set("preferences", state.prefs);
        emit("settings:updated", { preferences: { ...state.prefs } });
    }

    function applyPreferences() {
        if (!state.shell || !state.desktop) return;
        state.shell.style.setProperty("--os2-accent", state.prefs.accent);
        state.shell.style.setProperty("--os2-bg", state.prefs.theme === "light" ? "#dce6e1" : "#10191c");
        state.shell.style.setProperty("--os2-text", state.prefs.theme === "light" ? "#17231e" : "#e8f1ed");
        state.shell.dataset.theme = state.prefs.theme;
        state.desktop.dataset.wallpaper = state.prefs.wallpaper;
        if (state.taskbar) {
            state.taskbar.dataset.position = state.prefs.taskbarPosition;
            state.taskbar.querySelector(".os2-clock").hidden = !state.prefs.showClock;
        }
        if (state.appMenu) {
            state.appMenu.style.bottom = state.prefs.taskbarPosition === "top" ? "auto" : "58px";
            state.appMenu.style.top = state.prefs.taskbarPosition === "top" ? "58px" : "auto";
        }
        if (state.notificationCenter) {
            state.notificationCenter.style.bottom = state.prefs.taskbarPosition === "top" ? "auto" : "58px";
            state.notificationCenter.style.top = state.prefs.taskbarPosition === "top" ? "58px" : "auto";
        }
        if (state.toastStack) state.toastStack.style.top = state.prefs.taskbarPosition === "top" ? "64px" : "14px";
        state.desktop.querySelectorAll(".os2-desktop-icon").forEach((icon, index) => {
            const saved = state.prefs.shortcuts[icon.dataset.appId];
            icon.style.left = `${saved && Number.isFinite(saved.x) ? saved.x : 0}px`;
            icon.style.top = `${saved && Number.isFinite(saved.y) ? saved.y : index * 82}px`;
        });
    }

    function getWindow(id) {
        if (state.windows.has(id)) return state.windows.get(id);
        for (const record of state.windows.values()) {
            if (record.appId === id) return record;
        }
        return null;
    }

    function windowAction(action, id) {
        const record = getWindow(id);
        if (!record) return false;
        if (action === "close") return closeInstance(record.instanceId);
        if (action === "focus") return focusWindow(record);
        if (action === "minimize") {
            record.element.classList.add("is-minimized");
            record.minimized = true;
            updateTaskbar();
            emit("window:minimized", { appId: record.appId, instanceId: record.instanceId });
            return true;
        }
        if (action === "maximize") return maximizeWindow(record);
        if (action === "restore") {
            if (record.maximized) restoreWindow(record);
            else if (record.minimized) {
                record.minimized = false;
                record.element.classList.remove("is-minimized");
                focusWindow(record);
            } else return false;
            return true;
        }
        return false;
    }

    function registerApp(definition) {
        console.log(`[DEBUG:SYSTEM] Registrerer app: ${definition.id}`);
        if (!definition || typeof definition !== "object") throw new TypeError("App definition must be an object.");
        const { id, name, icon, version, description, entrypoint } = definition;
        if (typeof id !== "string" || !APP_ID_PATTERN.test(id)) throw new TypeError(`Invalid application id: ${id}`);
        if (state.apps.has(id)) throw new Error(`Application "${id}" is already registered.`);
        if (![name, icon, version, description].every(value => typeof value === "string" && value.trim())) {
            throw new TypeError(`Application "${id}" requires a name, icon, version, and description.`);
        }
        if (typeof entrypoint !== "function") throw new TypeError(`Application "${id}" requires an entrypoint function.`);
        if (definition.permissions !== undefined && (!Array.isArray(definition.permissions) || !definition.permissions.every(permission => typeof permission === "string" && permission.trim()))) {
            throw new TypeError(`Application "${id}" permissions must be an array of non-empty strings.`);
        }
        const dimensions = definition.window || {};
        const app = {
            ...definition,
            category: typeof definition.category === "string" && definition.category.trim() ? definition.category.trim() : "Uncategorized",
            window: {
                width: Number.isFinite(dimensions.width) ? dimensions.width : 620,
                height: Number.isFinite(dimensions.height) ? dimensions.height : 420,
                minWidth: Number.isFinite(dimensions.minWidth) ? dimensions.minWidth : 300,
                minHeight: Number.isFinite(dimensions.minHeight) ? dimensions.minHeight : 220
            },
            permissions: Array.isArray(definition.permissions) ? [...definition.permissions] : [],
            multiple: definition.multiple === true
        };
        if (app.window.minWidth < 220 || app.window.minHeight < 160 ||
            app.window.width < app.window.minWidth || app.window.height < app.window.minHeight) {
            throw new RangeError(`Application "${id}" has invalid window dimensions.`);
        }
        state.apps.set(id, app);
        if (state.desktop) {
            const icons = state.desktop.querySelector(".os2-desktop-icons");
            icons.append(createDesktopShortcut(app, icons.children.length));
            state.appMenu.querySelector(".os2-app-list").append(createLauncherEntry(app));
        }
        emit("app:registered", { appId: id, name, version });
        return { id, name, version, permissions: [...app.permissions] };
    }

    function launchApp(appId, options = {}) {
        console.log(`[DEBUG:SYSTEM] Forsøker å starte app: ${appId}`);
        if (!state.active) throw new Error("The MATS-OS desktop is not running.");
        const app = state.apps.get(appId);
        if (!app) throw new Error(`Application "${appId}" is not registered.`);
        const existing = [...state.running.values()].find(record => record.appId === appId);
        if (existing && !app.multiple) {
            if (existing.minimized) windowAction("restore", existing.instanceId);
            else focusWindow(state.windows.get(existing.instanceId));
            return existing.instanceId;
        }

        const instanceId = `${appId}-${state.nextInstance++}`;
        const controller = new AbortController();
        const appContext = {
            MatsOS: api,
            instanceId,
            appId,
            signal: controller.signal,
            notify: notification => api.notifications.create(notification),
            subscribe: (eventName, listener) => {
                const token = subscribe(eventName, listener);
                controller.signal.addEventListener("abort", () => unsubscribe(token), { once: true });
                return token;
            },
            log: (level, message, detail) => log(level, `[${appId}] ${message}`, detail)
        };

        try {
            const content = app.entrypoint(appContext);
            if (!(content instanceof Node)) throw new TypeError(`Application "${appId}" did not return a DOM node.`);
            const record = createWindow(app, instanceId, content, controller);
            console.log(`[DEBUG:SYSTEM] Vellykket start av app: ${appId} (${instanceId})`);
            state.running.set(instanceId, { appId, instanceId, startedAt: Date.now(), controller });
            state.windows.set(instanceId, record);
            focusWindow(record);
            updateTaskbar();
            emit("app:launched", { appId, instanceId, name: app.name });
            log("info", `Launched ${app.name}`, { appId, instanceId });
            return instanceId;
        } catch (error) {
            controller.abort();
            log("error", `Could not launch ${app.name}`, error instanceof Error ? error.message : String(error));
            api.notifications.create({ title: "Application failed to start", message: `${app.name}: ${error.message}`, type: "error" });
            throw error;
        }
    }

    function closeInstance(instanceId) {
        console.log(`[DEBUG:SYSTEM] Lukker instans: ${instanceId}`);
        const running = state.running.get(instanceId);
        if (!running) return false;
        const record = state.windows.get(instanceId);
        running.controller.abort();
        if (record) {
            record.element.remove();
            state.windows.delete(instanceId);
        }
        state.running.delete(instanceId);
        if (state.focus === instanceId) state.focus = null;
        updateTaskbar();
        emit("app:closed", { appId: running.appId, instanceId });
        log("info", `Closed ${running.appId}`, { instanceId });
        return true;
    }

    function closeApp(appId) {
        const instances = [...state.running.values()].filter(item => item.appId === appId);
        return instances.reduce((count, item) => count + (closeInstance(item.instanceId) ? 1 : 0), 0);
    }

    function focusWindow(record) {
        if (!record || !record.element.isConnected) return false;
        for (const item of state.windows.values()) item.element.classList.remove("is-focused");
        record.minimized = false;
        record.element.classList.remove("is-minimized");
        record.element.classList.add("is-focused");
        record.element.style.zIndex = String(++state.zIndex);
        state.focus = record.instanceId;
        updateTaskbar();
        emit("window:focused", { appId: record.appId, instanceId: record.instanceId });
        return true;
    }

    function workArea() {
        const rect = state.desktop.getBoundingClientRect();
        const taskbarHeight = state.taskbar ? state.taskbar.getBoundingClientRect().height : 50;
        const top = state.prefs.taskbarPosition === "top" ? taskbarHeight : 0;
        const bottom = state.prefs.taskbarPosition === "bottom" ? taskbarHeight : 0;
        return { width: rect.width, height: Math.max(100, rect.height - top - bottom), top, bottom, taskbarHeight };
    }

    function constrainWindow(record) {
        if (!record || record.maximized) return;
        const area = workArea();
        const rect = record.element.getBoundingClientRect();
        const width = Math.min(rect.width, area.width);
        const height = Math.min(rect.height, area.height);
        const left = Math.max(0, Math.min(parseFloat(record.element.style.left) || 0, area.width - width));
        const top = Math.max(area.top, Math.min(parseFloat(record.element.style.top) || area.top, area.height - height + area.top));
        record.element.style.width = `${width}px`;
        record.element.style.height = `${height}px`;
        record.element.style.left = `${left}px`;
        record.element.style.top = `${top}px`;
    }

    function createWindow(app, instanceId, content, controller) {
        console.log(`[DEBUG:WINDOW] Oppretter vindu for: ${instanceId} (${app.id})`);
        const area = workArea();
        const width = Math.min(app.window.width, Math.max(app.window.minWidth, area.width - 24), area.width);
        const height = Math.min(app.window.height, Math.max(app.window.minHeight, area.height - 24), area.height);
        const offset = (state.windows.size % 8) * 24;
        const element = $("section", "os2-window");
        element.setAttribute("role", "dialog");
        element.setAttribute("aria-label", app.name);
        element.dataset.instanceId = instanceId;
        element.dataset.appId = app.id;
        element.style.width = `${width}px`;
        element.style.height = `${height}px`;
        element.style.left = `${Math.max(0, (area.width - width) / 2 + offset - 84)}px`;
        element.style.top = `${Math.max(area.top, area.top + (area.height - height) / 2 + offset - 55)}px`;
        element.style.zIndex = String(++state.zIndex);

        const titlebar = $("header", "os2-window-titlebar");
        const title = $("span", "os2-window-title", `${app.icon}  ${app.name}`);
        const controls = $("div", "os2-window-controls");
        const controlItems = [
            ["minimize", "−", "Minimize"],
            ["maximize", "□", "Maximize"],
            ["close", "×", "Close"]
        ];
        for (const [action, glyph, label] of controlItems) {
            const button = $("button", "", glyph);
            button.type = "button";
            button.dataset.action = action;
            button.setAttribute("aria-label", label);
            button.addEventListener("click", () => windowAction(action, instanceId), { signal: controller.signal });
            controls.append(button);
        }
        titlebar.append(title, controls);
        const body = $("div", "os2-window-content");
        body.append(content);
        const resizeHandle = $("div", "os2-resize-handle");
        resizeHandle.setAttribute("aria-hidden", "true");
        element.append(titlebar, body, resizeHandle);
        state.desktop.append(element);

        element.addEventListener("pointerdown", () => focusWindow(state.windows.get(instanceId)), { signal: controller.signal });
        titlebar.addEventListener("dblclick", event => {
            if (event.target.closest("button")) return;
            windowAction("maximize", instanceId);
        }, { signal: controller.signal });
        titlebar.addEventListener("pointerdown", event => {
            if (event.button !== 0 || event.target.closest("button")) return;
            const record = state.windows.get(instanceId);
            if (!record || record.maximized) return;
            focusWindow(record);
            const startX = event.clientX;
            const startY = event.clientY;
            const left = parseFloat(element.style.left);
            const top = parseFloat(element.style.top);
            const move = moveEvent => {
                const bounds = workArea();
                const windowWidth = element.getBoundingClientRect().width;
                const windowHeight = element.getBoundingClientRect().height;
                element.style.left = `${Math.max(0, Math.min(left + moveEvent.clientX - startX, bounds.width - Math.min(80, windowWidth)))}px`;
                element.style.top = `${Math.max(bounds.top, Math.min(top + moveEvent.clientY - startY, bounds.height + bounds.top - 36))}px`;
            };
            const stop = () => {
                titlebar.removeEventListener("pointermove", move);
                titlebar.removeEventListener("pointerup", stop);
                titlebar.removeEventListener("pointercancel", stop);
                snapWindow(record);
            };
            titlebar.addEventListener("pointermove", move, { signal: controller.signal });
            titlebar.addEventListener("pointerup", stop, { once: true, signal: controller.signal });
            titlebar.addEventListener("pointercancel", stop, { once: true, signal: controller.signal });
            titlebar.setPointerCapture(event.pointerId);
            event.preventDefault();
        }, { signal: controller.signal });

        resizeHandle.addEventListener("pointerdown", event => {
            event.preventDefault();
            event.stopPropagation();
            const record = state.windows.get(instanceId);
            if (!record || record.maximized) return;
            focusWindow(record);
            const startX = event.clientX;
            const startY = event.clientY;
            const initial = element.getBoundingClientRect();
            const move = moveEvent => {
                const bounds = workArea();
                const maxWidth = Math.max(1, bounds.width - initial.left);
                const maxHeight = Math.max(1, bounds.height + bounds.top - initial.top);
                element.style.width = `${Math.min(maxWidth, Math.max(Math.min(app.window.minWidth, maxWidth), initial.width + moveEvent.clientX - startX))}px`;
                element.style.height = `${Math.min(maxHeight, Math.max(Math.min(app.window.minHeight, maxHeight), initial.height + moveEvent.clientY - startY))}px`;
            };
            const stop = () => {
                resizeHandle.removeEventListener("pointermove", move);
                resizeHandle.removeEventListener("pointerup", stop);
                resizeHandle.removeEventListener("pointercancel", stop);
            };
            resizeHandle.addEventListener("pointermove", move, { signal: controller.signal });
            resizeHandle.addEventListener("pointerup", stop, { once: true, signal: controller.signal });
            resizeHandle.addEventListener("pointercancel", stop, { once: true, signal: controller.signal });
            resizeHandle.setPointerCapture(event.pointerId);
        }, { signal: controller.signal });

        return { appId: app.id, instanceId, element, titlebar, minimized: false, maximized: false, previous: null, controller };
    }

    function snapWindow(record) {
        const area = workArea();
        const rect = record.element.getBoundingClientRect();
        if (rect.top <= area.top + 8) {
            maximizeWindow(record);
        } else if (rect.left <= 8) {
            record.element.style.left = "0px";
            record.element.style.top = `${area.top}px`;
            record.element.style.width = `${Math.floor(area.width / 2)}px`;
            record.element.style.height = `${area.height}px`;
        } else if (rect.right >= area.width - 8) {
            record.element.style.left = `${Math.floor(area.width / 2)}px`;
            record.element.style.top = `${area.top}px`;
            record.element.style.width = `${Math.ceil(area.width / 2)}px`;
            record.element.style.height = `${area.height}px`;
        } else constrainWindow(record);
    }

    function maximizeWindow(record) {
        if (record.maximized) return false;
        const rect = record.element.getBoundingClientRect();
        record.previous = { left: parseFloat(record.element.style.left), top: parseFloat(record.element.style.top), width: rect.width, height: rect.height };
        record.maximized = true;
        record.element.classList.add("is-maximized");
        record.element.style.left = "0";
        record.element.style.top = `${workArea().top}px`;
        record.element.style.width = "100%";
        record.element.style.height = `${workArea().height}px`;
        focusWindow(record);
        return true;
    }

    function restoreWindow(record) {
        if (!record.maximized || !record.previous) return false;
        record.maximized = false;
        record.element.classList.remove("is-maximized");
        record.element.style.left = `${record.previous.left}px`;
        record.element.style.top = `${record.previous.top}px`;
        record.element.style.width = `${record.previous.width}px`;
        record.element.style.height = `${record.previous.height}px`;
        record.previous = null;
        constrainWindow(record);
        focusWindow(record);
        return true;
    }

    function updateTaskbar() {
        if (!state.taskbar) return;
        state.taskbar.querySelectorAll(".os2-task-app").forEach(button => button.remove());
        for (const running of state.running.values()) {
            const app = state.apps.get(running.appId);
            const record = state.windows.get(running.instanceId);
            if (!app || !record) continue;
            const button = $("button", "os2-task-app", `${app.icon} ${app.name}`);
            button.type = "button";
            button.title = app.name;
            button.dataset.instanceId = running.instanceId;
            button.classList.toggle("is-minimized", record.minimized);
            button.setAttribute("aria-current", state.focus === running.instanceId ? "true" : "false");
            button.addEventListener("click", () => {
                if (record.minimized || state.focus === running.instanceId) windowAction("restore", running.instanceId);
                else focusWindow(record);
            });
            state.taskbar.insertBefore(button, state.taskbar.querySelector(".os2-task-spacer"));
        }
    }

    function createNotification(notification = {}) {
        if (!state.active) throw new Error("Notifications are available only during an active desktop session.");
        if (!notification || typeof notification !== "object" || typeof notification.title !== "string" || typeof notification.message !== "string") {
            throw new TypeError("Notifications require string title and message fields.");
        }
        const item = {
            id: `notice-${state.nextNotification++}`,
            title: notification.title.slice(0, 120),
            message: notification.message.slice(0, 1000),
            type: ["success", "warning", "error", "info"].includes(notification.type) ? notification.type : "info",
            createdAt: Date.now(),
            dismissed: false
        };
        state.notifications.unshift(item);
        if (state.notifications.length > 50) state.notifications.pop();
        renderNotifications();
        if (state.toastStack) {
            const toast = $("article", "os2-toast");
            toast.dataset.type = item.type;
            toast.dataset.id = item.id;
            toast.append($("strong", "", item.title), $("p", "", item.message));
            state.toastStack.prepend(toast);
            while (state.toastStack.children.length > 4) state.toastStack.lastElementChild.remove();
        }
        emit("notification:created", { ...item });
        const duration = Number.isFinite(notification.duration) ? Math.max(0, notification.duration) : 6000;
        if (duration > 0) {
            const timer = setTimeout(() => {
                state.timers.delete(timer);
                dismissNotification(item.id);
            }, duration);
            state.timers.add(timer);
        }
        return item.id;
    }

    function dismissNotification(id) {
        const item = state.notifications.find(entry => entry.id === id);
        if (!item || item.dismissed) return false;
        item.dismissed = true;
        item.dismissedAt = Date.now();
        if (state.toastStack) {
            for (const toast of state.toastStack.children) {
                if (toast.dataset.id === id) toast.remove();
            }
        }
        renderNotifications();
        return true;
    }

    function renderNotifications() {
        if (!state.notificationCenter) return;
        state.notificationCenter.replaceChildren($("h2", "", "Notifications"));
        if (!state.notifications.length) {
            state.notificationCenter.append($("p", "os2-empty", "No notifications."));
            return;
        }
        const clear = $("button", "os2-notice-dismiss", "Clear all");
        clear.type = "button";
        clear.addEventListener("click", clearNotifications);
        state.notificationCenter.querySelector("h2").append(clear);
        for (const item of state.notifications) {
            const notice = $("article", "os2-notice");
            notice.classList.toggle("is-dismissed", item.dismissed);
            if (!item.dismissed) {
                const dismiss = $("button", "os2-notice-dismiss", "×");
                dismiss.type = "button";
                dismiss.setAttribute("aria-label", `Dismiss ${item.title}`);
                dismiss.addEventListener("click", () => dismissNotification(item.id));
                notice.append(dismiss);
            }
            notice.append($("strong", "", item.title), $("p", "", item.message), $("small", "", `${item.type} · ${new Date(item.createdAt).toLocaleTimeString()}${item.dismissed ? " · dismissed" : ""}`));
            state.notificationCenter.append(notice);
        }
    }

    function clearNotifications() {
        state.notifications = [];
        if (state.toastStack) state.toastStack.replaceChildren();
        renderNotifications();
    }

    async function backendCheck(signal) {
        try {
            const response = await fetch("/api/checksession", { credentials: "same-origin", cache: "no-store", signal });
            if (!response.ok) throw new Error(`HTTP ${response.status}`);
            await response.json();
            state.backend = { connected: true, checkedAt: new Date().toISOString(), error: null };
            log("info", "Backend API is reachable", { endpoint: "/api/checksession", status: response.status });
        } catch (error) {
            state.backend = { connected: false, checkedAt: new Date().toISOString(), error: error.name === "AbortError" ? "Request timed out" : error.message };
            log("warning", "Backend API is unavailable; desktop continues offline", state.backend.error);
        }
    }

    function openFileDatabase() {
        return new Promise(resolve => {
            if (!("indexedDB" in window)) {
                state.fsMode = "localStorage";
                resolve(false);
                return;
            }
            let request;
            try {
                request = indexedDB.open("mats-os-v2-files", 1);
            } catch (error) {
                state.fsMode = "localStorage";
                log("warning", "IndexedDB could not be opened", error.message);
                resolve(false);
                return;
            }
            request.onupgradeneeded = () => {
                if (!request.result.objectStoreNames.contains("entries")) request.result.createObjectStore("entries", { keyPath: "id" });
            };
            request.onsuccess = () => {
                state.db = request.result;
                state.db.onversionchange = () => state.db.close();
                state.fsMode = "IndexedDB";
                resolve(true);
            };
            request.onerror = () => {
                state.fsMode = "localStorage";
                log("warning", "IndexedDB is unavailable; virtual files use browser preferences storage", request.error && request.error.message);
                resolve(false);
            };
            request.onblocked = () => {
                state.fsMode = "localStorage";
                log("warning", "IndexedDB open request was blocked by another tab");
                resolve(false);
            };
        });
    }

    function idbRequest(mode, operation) {
        return new Promise((resolve, reject) => {
            if (!state.db) return reject(new Error("IndexedDB is not available."));
            let transaction;
            try {
                transaction = state.db.transaction("entries", mode);
                const request = operation(transaction.objectStore("entries"));
                request.onsuccess = () => resolve(request.result);
                request.onerror = () => reject(request.error || new Error("Virtual file request failed."));
            } catch (error) {
                reject(error);
            }
        });
    }

    const virtualFiles = {
        async all() {
            if (state.db) return idbRequest("readonly", store => store.getAll());
            const entries = storage.get("files:virtual-files", null);
            if (Array.isArray(entries)) return entries;
            const seeded = [
                { id: "folder-documents", name: "Documents", type: "folder", parentId: null, createdAt: Date.now(), modifiedAt: Date.now() },
                { id: "file-readme", name: "Welcome.txt", type: "file", parentId: null, content: "MATS-OS virtual files live in this browser profile. They are not files on the Ubuntu server.", createdAt: Date.now(), modifiedAt: Date.now() }
            ];
            storage.set("files:virtual-files", seeded);
            return seeded;
        },
        async persist(entries) {
            if (state.db) {
                await new Promise((resolve, reject) => {
                    const transaction = state.db.transaction("entries", "readwrite");
                    const store = transaction.objectStore("entries");
                    store.clear();
                    entries.forEach(entry => store.put(entry));
                    transaction.oncomplete = resolve;
                    transaction.onerror = () => reject(transaction.error || new Error("Could not save virtual files."));
                    transaction.onabort = () => reject(transaction.error || new Error("Virtual file save was aborted."));
                });
            } else {
                storage.set("files:virtual-files", entries);
            }
        },
        async initialize() {
            let entries = await this.all();
            if (!entries.length) {
                entries = [
                    { id: "folder-documents", name: "Documents", type: "folder", parentId: null, createdAt: Date.now(), modifiedAt: Date.now() },
                    { id: "file-readme", name: "Welcome.txt", type: "file", parentId: null, content: "MATS-OS virtual files live in this browser profile. They are not files on the Ubuntu server.", createdAt: Date.now(), modifiedAt: Date.now() }
                ];
                await this.persist(entries);
            }
            return entries;
        },
        async update(updater) {
            const entries = await this.all();
            const updated = await updater(entries);
            await this.persist(updated);
            return updated;
        }
    };

    function setTheme(theme) {
        if (!["dark", "light"].includes(theme)) throw new TypeError(`Unknown theme "${theme}".`);
        if (!state.prefs) {
            const saved = storage.get("preferences", {});
            state.prefs = { ...defaultPreferences(), ...(saved && typeof saved === "object" ? saved : {}) };
        }
        state.prefs.theme = theme;
        savePreferences();
        applyPreferences();
        emit("theme:changed", { theme });
        return theme;
    }

    const api = {
        version: VERSION,
        window: {
            open(appId, options) { return launchApp(appId, options); },
            close(id) { return windowAction("close", id); },
            minimize(id) { return windowAction("minimize", id); },
            maximize(id) { return windowAction("maximize", id); },
            restore(id) { return windowAction("restore", id); },
            focus(id) { const record = getWindow(id); return focusWindow(record); }
        },
        apps: {
            register: registerApp,
            launch: launchApp,
            close: closeApp,
            getRunning() { return [...state.running.values()].map(({ appId, instanceId, startedAt }) => ({ appId, instanceId, startedAt })); },
            getInfo(id) {
                const app = state.apps.get(id);
                return app ? {                 id: app.id, name: app.name, icon: app.icon, version: app.version, description: app.description, category: app.category, permissions: [...app.permissions], multiple: app.multiple } : null;
            }
        },
        notifications: {
            create: createNotification,
            dismiss: dismissNotification,
            clear: clearNotifications,
            getAll() { return state.notifications.map(item => ({ ...item })); }
        },
        storage,
        events: { emit, subscribe, unsubscribe },
        theme: {
            getCurrent() {
                if (state.prefs) return state.prefs.theme;
                const saved = storage.get("preferences", {});
                return saved && saved.theme === "light" ? "light" : "dark";
            },
            set: setTheme,
            getAvailable() { return [{ id: "dark", name: "Dark" }, { id: "light", name: "Light" }]; }
        },
        system: {
            getVersion() { return VERSION; },
            getStatus() { return { active: state.active, backend: { ...state.backend }, storage: storage.getInfo(), runningApplications: state.running.size }; },
            getCapabilities() { return { indexedDB: "indexedDB" in window, localStorage: (() => { try { return Boolean(window.localStorage); } catch (_) { return false; } })(), backendApi: ["/api/checksession"], websockets: ["/ws/"] }; }
        }
    };

    function appDefinitions() {
        return [
            {
                id: "settings", name: "Settings", icon: "⚙", version: VERSION,
                category: "System",
                description: "Personalize the desktop, taskbar and installed applications.",
                window: { width: 640, height: 560, minWidth: 340, minHeight: 300 },
                permissions: ["preferences:read", "preferences:write"], entrypoint: settingsApp
            },
            {
                id: "files", name: "File Explorer", icon: "▣", version: VERSION,
                category: "Productivity",
                description: "Manage virtual files stored in this browser profile.",
                window: { width: 760, height: 520, minWidth: 360, minHeight: 300 },
                permissions: ["virtual-files:read", "virtual-files:write"], multiple: true, entrypoint: filesApp
            },
            {
                id: "calculator", name: "Calculator", icon: "＋", version: VERSION,
                category: "Utilities",
                description: "A keyboard-friendly calculator with session history.",
                window: { width: 350, height: 500, minWidth: 280, minHeight: 360 },
                permissions: [], multiple: true, entrypoint: calculatorApp
            },
            {
                id: "monitor", name: "System Monitor", icon: "▥", version: VERSION,
                category: "System",
                description: "Inspect this browser session and real backend connectivity.",
                window: { width: 550, height: 430, minWidth: 320, minHeight: 300 },
                permissions: ["backend:status"], entrypoint: monitorApp
            },
            {
                id: "console", name: "Developer Console", icon: "⌘", version: VERSION,
                category: "Developer",
                description: "Review internal events, API state and application registrations.",
                window: { width: 720, height: 520, minWidth: 360, minHeight: 300 },
                permissions: ["diagnostics:read"], entrypoint: consoleApp
            }
        ];
    }

    function settingsApp(context) {
        const root = $("div");
        root.append($("h2", "", "Personalize your desktop"));
        const theme = createSelect("Theme", state.prefs.theme, [["dark", "Dark"], ["light", "Light"]], "theme");
        const wallpaper = createSelect("Wallpaper", state.prefs.wallpaper, [["forest", "Forest"], ["dusk", "Dusk"], ["ocean", "Ocean"], ["plain", "Plain"]], "wallpaper");
        root.append(theme, wallpaper);
        const accent = $("label", "", "Accent color");
        const color = $("input");
        color.type = "color";
        color.value = state.prefs.accent;
        color.dataset.preference = "accent";
        accent.append(color);
        root.append(accent);

        const taskbarPosition = createSelect("Taskbar position", state.prefs.taskbarPosition, [["bottom", "Bottom"], ["top", "Top"]], "taskbarPosition");
        root.append(taskbarPosition);
        const clockLabel = $("label");
        const clock = $("input");
        clock.type = "checkbox";
        clock.checked = state.prefs.showClock;
        clock.dataset.preference = "showClock";
        clockLabel.append(clock, document.createTextNode(" Show clock and date"));
        root.append(clockLabel);

        const updatePreference = event => {
            const key = event.target.dataset.preference;
            if (!key) return;
            state.prefs[key] = event.target.type === "checkbox" ? event.target.checked : event.target.value;
            savePreferences();
            applyPreferences();
            if (key === "theme") emit("theme:changed", { theme: state.prefs.theme });
            context.notify({ title: "Settings saved", message: `${key} preference updated.`, type: "success", duration: 2500 });
        };
        root.addEventListener("change", updatePreference, { signal: context.signal });

        root.append($("h3", "", "Applications"));
        const registry = $("div", "os2-card-grid");
        const renderRegistry = () => {
            registry.replaceChildren();
            for (const app of state.apps.values()) {
                const card = $("div", "os2-setting-section");
                card.append($("strong", "", `${app.icon} ${app.name}`), $("p", "", `${app.category} · ${app.description} · v${app.version}`));
                const launch = $("button", "", "Launch");
                launch.type = "button";
                launch.addEventListener("click", () => api.apps.launch(app.id), { signal: context.signal });
                card.append(launch);
                registry.append(card);
            }
        };
        renderRegistry();
        context.subscribe("app:registered", renderRegistry);
        root.append(registry);

        const storageInfo = storage.getInfo();
        const info = $("div", "os2-setting-section");
        info.style.marginTop = "12px";
        info.append($("h3", "", "Storage information"), $("p", "", `Preferences: ${formatBytes(storageInfo.preferenceBytes)} · Virtual files: ${storageInfo.virtualFileStorage} · Stored in this browser only.`));
        root.append(info);
        return root;
    }

    function createSelect(labelText, selected, options, preference) {
        const label = $("label", "", labelText);
        const select = $("select");
        select.dataset.preference = preference;
        for (const [value, text] of options) {
            const option = $("option", "", text);
            option.value = value;
            option.selected = value === selected;
            select.append(option);
        }
        label.append(select);
        return label;
    }

    function formatBytes(bytes) {
        if (bytes < 1024) return `${bytes} B`;
        return `${(bytes / 1024).toFixed(1)} KB`;
    }

    function filesApp(context) {
        const root = $("div");
        const toolbar = $("div", "os2-file-toolbar");
        const search = $("input");
        search.type = "search";
        search.placeholder = "Search this folder";
        search.setAttribute("aria-label", "Search files");
        const sort = $("select");
        sort.setAttribute("aria-label", "Sort files");
        [["name", "Name"], ["type", "Type"], ["modified", "Modified"]].forEach(([value, name]) => {
            const option = $("option", "", name);
            option.value = value;
            sort.append(option);
        });
        const up = $("button", "", "Up");
        up.type = "button";
        const newFolder = $("button", "", "New folder");
        const newFile = $("button", "", "New text file");
        toolbar.append(search, sort, up, newFolder, newFile);
        const breadcrumb = $("div", "os2-breadcrumb");
        const table = $("table", "os2-file-table");
        const head = $("thead");
        const header = $("tr");
        ["Name", "Type", "Modified", "Actions"].forEach(value => header.append($("th", "", value)));
        head.append(header);
        const body = $("tbody");
        table.append(head, body);
        root.append($("h2", "", "Virtual files"), $("p", "", "These items are stored in this browser, not on the Ubuntu server."), toolbar, breadcrumb, table);

        let entries = [];
        let currentFolder = null;
        let sortBy = "name";
        const pathFor = folderId => {
            const path = [];
            let current = entries.find(item => item.id === folderId);
            while (current) {
                path.unshift(current);
                current = entries.find(item => item.id === current.parentId);
            }
            return path;
        };
        const render = () => {
            breadcrumb.textContent = `Home${pathFor(currentFolder).map(item => ` / ${item.name}`).join("")}`;
            up.disabled = currentFolder === null;
            body.replaceChildren();
            const query = search.value.trim().toLocaleLowerCase();
            const current = entries.filter(item => item.parentId === currentFolder && item.name.toLocaleLowerCase().includes(query));
            current.sort((a, b) => sortBy === "type" ? a.type.localeCompare(b.type) || a.name.localeCompare(b.name) :
                sortBy === "modified" ? b.modifiedAt - a.modifiedAt : a.name.localeCompare(b.name));
            if (!current.length) {
                const row = $("tr");
                const cell = $("td", "", "This folder is empty.");
                cell.colSpan = 4;
                row.append(cell);
                body.append(row);
            }
            for (const item of current) {
                const row = $("tr");
                row.dataset.id = item.id;
                const name = $("td", "", `${item.type === "folder" ? "📁" : "📄"} ${item.name}`);
                const type = $("td", "", item.type);
                const modified = $("td", "", new Date(item.modifiedAt).toLocaleString());
                const actions = $("td");
                const rename = $("button", "", "Rename");
                rename.type = "button";
                rename.addEventListener("click", event => {
                    event.stopPropagation();
                    const value = window.prompt("New name", item.name);
                    if (value && value.trim()) mutate(async all => all.map(entry => entry.id === item.id ? { ...entry, name: value.trim().slice(0, 120), modifiedAt: Date.now() } : entry));
                }, { signal: context.signal });
                const remove = $("button", "", "Delete");
                remove.type = "button";
                remove.addEventListener("click", event => {
                    event.stopPropagation();
                    if (window.confirm(`Delete "${item.name}" and its contents?`)) {
                        mutate(async all => {
                            const removed = new Set([item.id]);
                            let changed = true;
                            while (changed) {
                                changed = false;
                                all.forEach(entry => {
                                    if (removed.has(entry.parentId) && !removed.has(entry.id)) {
                                        removed.add(entry.id);
                                        changed = true;
                                    }
                                });
                            }
                            if (removed.has(currentFolder)) currentFolder = null;
                            return all.filter(entry => !removed.has(entry.id));
                        });
                    }
                }, { signal: context.signal });
                actions.append(rename, document.createTextNode(" "), remove);
                row.append(name, type, modified, actions);
                row.addEventListener("dblclick", () => {
                    if (item.type === "folder") {
                        currentFolder = item.id;
                        render();
                    } else {
                        openTextFile(item, context);
                    }
                }, { signal: context.signal });
                body.append(row);
            }
            const parent = pathFor(currentFolder).at(-1);
            if (currentFolder && !parent) currentFolder = null;
        };
        const mutate = async updater => {
            try {
                const next = await virtualFiles.update(updater);
                entries = next;
                render();
            } catch (error) {
                context.log("error", "Virtual file change failed", error.message);
                context.notify({ title: "File operation failed", message: error.message, type: "error" });
            }
        };
        search.addEventListener("input", render, { signal: context.signal });
        sort.addEventListener("change", () => { sortBy = sort.value; render(); }, { signal: context.signal });
        up.addEventListener("click", () => {
            const current = entries.find(item => item.id === currentFolder);
            currentFolder = current ? current.parentId : null;
            render();
        }, { signal: context.signal });
        newFolder.addEventListener("click", () => {
            const name = window.prompt("Folder name");
            if (name && name.trim()) mutate(async all => [...all, { id: crypto.randomUUID(), name: name.trim().slice(0, 120), type: "folder", parentId: currentFolder, createdAt: Date.now(), modifiedAt: Date.now() }]);
        }, { signal: context.signal });
        newFile.addEventListener("click", () => {
            const name = window.prompt("Text file name", "Untitled.txt");
            if (name && name.trim()) {
                const content = window.prompt("File contents", "");
                if (content !== null) mutate(async all => [...all, { id: crypto.randomUUID(), name: name.trim().slice(0, 120), type: "file", parentId: currentFolder, content, createdAt: Date.now(), modifiedAt: Date.now() }]);
            }
        }, { signal: context.signal });

        virtualFiles.initialize().then(result => {
            entries = result;
            render();
        }).catch(error => {
            context.log("error", "Could not initialize virtual files", error.message);
            root.append($("p", "", `File storage is unavailable: ${error.message}`));
        });
        return root;
    }

    function openTextFile(file, context) {
        const text = window.prompt(`${file.name}\nEdit text. Cancel to leave unchanged.`, file.content || "");
        if (text === null) return;
        virtualFiles.update(entries => entries.map(item => item.id === file.id ? { ...item, content: text, modifiedAt: Date.now() } : item))
            .then(() => context.notify({ title: "File saved", message: `${file.name} updated.`, type: "success", duration: 2500 }))
            .catch(error => context.notify({ title: "Save failed", message: error.message, type: "error" }));
    }

    function calculatorApp(context) {
        const root = $("div", "os2-calc");
        const display = $("div", "os2-calc-display", "0");
        display.setAttribute("aria-live", "polite");
        const grid = $("div", "os2-calc-grid");
        const history = $("div", "os2-calc-history");
        let expression = "";
        let historyItems = [];
        const keys = ["C", "⌫", "%", "÷", "7", "8", "9", "×", "4", "5", "6", "−", "1", "2", "3", "+", "±", "0", ".", "="];
        const updateDisplay = () => { display.textContent = expression || "0"; };
        const calculate = () => {
            try {
                const result = evaluateExpression(expression.replaceAll("×", "*").replaceAll("÷", "/").replaceAll("−", "-"));
                if (!Number.isFinite(result)) throw new Error("Result is not a finite number.");
                const rounded = Number(result.toPrecision(12));
                historyItems.unshift(`${expression} = ${rounded}`);
                historyItems = historyItems.slice(0, 20);
                history.textContent = historyItems.join("  ·  ");
                expression = String(rounded);
            } catch (error) {
                context.notify({ title: "Invalid calculation", message: error.message, type: "warning", duration: 3500 });
                expression = "";
            }
            updateDisplay();
        };
        const handle = key => {
            if (key === "C") expression = "";
            else if (key === "⌫") expression = expression.slice(0, -1);
            else if (key === "=") return calculate();
            else if (key === "±") {
                const match = expression.match(/(-?\d*\.?\d+)$/);
                if (match) expression = expression.slice(0, match.index) + (match[1].startsWith("-") ? match[1].slice(1) : `-${match[1]}`);
                else if (!expression) expression = "-";
            } else if (key === "%") expression = expression.replace(/(\d*\.?\d+)$/, match => String(Number(match) / 100));
            else expression += ({ "÷": "/", "×": "*", "−": "-" })[key] || key;
            updateDisplay();
        };
        keys.forEach(key => {
            const button = $("button", "", key);
            button.type = "button";
            button.addEventListener("click", () => handle(key), { signal: context.signal });
            grid.append(button);
        });
        root.append(display, grid, $("h3", "", "History"), history);
        root.addEventListener("keydown", event => {
            if (/^[0-9.]$/.test(event.key)) handle(event.key);
            else if (["+", "-", "*", "/"].includes(event.key)) handle(({ "*": "×", "/": "÷", "-": "−" })[event.key] || event.key);
            else if (event.key === "Enter" || event.key === "=") { event.preventDefault(); handle("="); }
            else if (event.key === "Backspace") handle("⌫");
            else if (event.key === "Escape") handle("C");
        }, { signal: context.signal });
        root.tabIndex = 0;
        return root;
    }

    function evaluateExpression(source) {
        let position = 0;
        const skip = () => { while (/\s/.test(source[position] || "")) position += 1; };
        const number = () => {
            skip();
            const start = position;
            if (source[position] === "+" || source[position] === "-") position += 1;
            while (/[0-9.]/.test(source[position] || "")) position += 1;
            const raw = source.slice(start, position);
            if (!raw || !/\d/.test(raw) || (raw.match(/\./g) || []).length > 1) throw new Error("Enter a valid arithmetic expression.");
            return Number(raw);
        };
        const factor = () => {
            skip();
            if (source[position] === "(") {
                position += 1;
                const value = expression();
                skip();
                if (source[position++] !== ")") throw new Error("Missing closing parenthesis.");
                return value;
            }
            return number();
        };
        const term = () => {
            let value = factor();
            while (true) {
                skip();
                const operator = source[position];
                if (operator !== "*" && operator !== "/") break;
                position += 1;
                const right = factor();
                value = operator === "*" ? value * right : value / right;
            }
            return value;
        };
        const expression = () => {
            let value = term();
            while (true) {
                skip();
                const operator = source[position];
                if (operator !== "+" && operator !== "-") break;
                position += 1;
                const right = term();
                value = operator === "+" ? value + right : value - right;
            }
            return value;
        };
        const result = expression();
        skip();
        if (position !== source.length) throw new Error("Enter a valid arithmetic expression.");
        return result;
    }

    function monitorApp(context) {
        const root = $("div");
        root.append($("h2", "", "System Monitor"), $("p", "", "Host metrics are shown only when the server actually provides them."));
        const grid = $("div", "os2-card-grid");
        const cards = [
            ["Backend API", state.backend.connected ? "Connected" : "Unavailable"],
            ["Server uptime", "Not provided by current API"],
            ["CPU usage", "Not provided by current API"],
            ["Memory usage", "Not provided by current API"],
            ["Disk usage", "Not provided by current API"],
            ["Network", navigator.onLine ? "Browser reports online" : "Browser reports offline"],
            ["Desktop session", "Running"]
        ];
        cards.forEach(([label, value]) => {
            const card = $("div", "os2-stat");
            card.append($("small", "", label), $("strong", "", value));
            grid.append(card);
        });
        root.append(grid, $("p", "", `Backend endpoint: /api/checksession · ${state.backend.checkedAt ? new Date(state.backend.checkedAt).toLocaleString() : "not checked"}${state.backend.error ? ` · ${state.backend.error}` : ""}`));
        const refresh = $("button", "", "Check backend connection");
        refresh.type = "button";
        refresh.addEventListener("click", async () => {
            refresh.disabled = true;
            await backendCheck(context.signal);
            const replacement = monitorApp(context);
            root.replaceWith(replacement);
        }, { signal: context.signal });
        root.append(refresh);
        const session = $("div", "os2-setting-section");
        session.style.marginTop = "12px";
        session.append($("small", "", "Browser session elapsed"), $("strong", "", formatDuration(Date.now() - state.sessionStartedAt)));
        root.append(session);
        return root;
    }

    function formatDuration(milliseconds) {
        const seconds = Math.floor(milliseconds / 1000);
        return `${Math.floor(seconds / 3600)}h ${Math.floor((seconds % 3600) / 60)}m ${seconds % 60}s`;
    }

    function consoleApp(context) {
        const root = $("div");
        root.append($("h2", "", "Developer Console"), $("p", "", "Diagnostics are local to this desktop session. No command execution is available."));
        const details = $("div", "os2-card-grid");
        const backend = $("div", "os2-stat");
        backend.append($("small", "", "Backend API"), $("strong", "", state.backend.connected ? "Connected" : `Unavailable: ${state.backend.error || "not checked"}`));
        const registry = $("div", "os2-stat");
        registry.append($("small", "", "Registered applications"), $("strong", "", String(state.apps.size)));
        details.append(backend, registry);
        root.append(details);
        root.append($("h3", "", "Application registry"));
        const appRegistry = $("div", "os2-card-grid");
        const renderRegistry = () => {
            appRegistry.replaceChildren();
            for (const app of state.apps.values()) {
                const card = $("div", "os2-setting-section");
                const runningCount = [...state.running.values()].filter(item => item.appId === app.id).length;
                card.append(
                    $("strong", "", `${app.icon} ${app.name} · v${app.version}`),
                    $("p", "", `${app.category} · ${app.id} · ${runningCount ? `${runningCount} running` : "not running"}`),
                    $("p", "", app.description),
                    $("small", "", `Permissions: ${app.permissions.length ? app.permissions.join(", ") : "none"}`)
                );
                appRegistry.append(card);
            }
        };
        renderRegistry();
        context.subscribe("app:registered", renderRegistry);
        context.subscribe("app:launched", renderRegistry);
        context.subscribe("app:closed", renderRegistry);
        root.append(appRegistry);
        const logView = $("div", "os2-console-log");
        const renderLogs = () => {
            logView.replaceChildren();
            const items = [
                ...state.logs.map(item => ({ ...item, category: "log" })),
                ...state.eventHistory.map(item => ({ ...item, level: "info", message: item.name, detail: item.payload, category: "event" }))
            ].sort((a, b) => a.time.localeCompare(b.time)).slice(-100);
            for (const item of items) {
                let serialized = "";
                if (item.detail) {
                    if (typeof item.detail === "string") serialized = item.detail;
                    else {
                        try {
                            serialized = JSON.stringify(item.detail);
                        } catch (_) {
                            serialized = "[unserializable payload]";
                        }
                    }
                }
                const detail = serialized ? ` — ${serialized}` : "";
                const line = $("div", "os2-console-entry", `${new Date(item.time).toLocaleTimeString()} [${item.category === "event" ? "EVENT" : item.level.toUpperCase()}] ${item.message}${detail}`);
                line.dataset.level = item.level;
                logView.append(line);
            }
            logView.scrollTop = logView.scrollHeight;
        };
        root.append($("h3", "", "Event and diagnostic history"), logView);
        const actions = $("div", "os2-form-row");
        const refresh = $("button", "", "Refresh");
        const clear = $("button", "", "Clear session history");
        refresh.type = clear.type = "button";
        refresh.addEventListener("click", renderLogs, { signal: context.signal });
        clear.addEventListener("click", () => { state.logs = []; state.eventHistory = []; renderLogs(); }, { signal: context.signal });
        actions.append(refresh, clear);
        root.append(actions);
        renderLogs();
        const token = subscribe("diagnostics:log", renderLogs);
        context.signal.addEventListener("abort", () => unsubscribe(token), { once: true });
        for (const eventName of ["app:registered", "app:launched", "app:closed", "window:focused", "window:minimized", "theme:changed", "settings:updated", "system:ready", "system:error", "system:stopped", "notification:created"]) {
            context.subscribe(eventName, renderLogs);
        }
        return root;
    }

    function createDesktopShortcut(app, index) {
        // DEBUG: Oppretter nytt skrivebordsikon
        console.log(`[DEBUG] Oppretter snarvei for app: ${app.id}`);
        const button = $("button", "os2-desktop-icon");
        button.type = "button";
        button.dataset.appId = app.id;
        button.append($("span", "os2-icon-glyph", app.icon), $("span", "", app.name));

        const saved = state.prefs.shortcuts[app.id];
        button.style.left = `${saved && Number.isFinite(saved.x) ? saved.x : 0}px`;
        button.style.top = `${saved && Number.isFinite(saved.y) ? saved.y : index * 82}px`;

        // Bruk en enkel 'click' for å unngå dobbelklikk-problemer på desktop
        button.addEventListener("click", (event) => {
            // DEBUG: Sjekker klikk-hendelse
            console.log(`[DEBUG] Klikk registrert på: ${app.id}, Drag-status: ${button.dataset.dragged}`);
        event.preventDefault();
            event.stopPropagation();

            // Sjekk om vi nettopp dro ikonet
            if (button.dataset.dragged === "true") {
                console.log(`[DEBUG] Ignorerer klikk pga drag: ${app.id}`);
                button.dataset.dragged = "false";
                return;
            }
            console.log(`[DEBUG] Starter app: ${app.id}`);
            api.apps.launch(app.id);
        });

        // Bruk mousedown istedenfor pointerdown for å unngå pointer-capture-konflikter
        button.addEventListener("mousedown", (event) => {
            // DEBUG: Starter drag-sekvens
            console.log(`[DEBUG] Mousedown på ikon: ${app.id}`);
            event.stopPropagation();
            startShortcutDrag(event, button);
        });

        return button;
    }

    function startShortcutDrag(event, button) {
        // DEBUG: Initialiserer drag-variabler
        console.log(`[DEBUG] Starter drag-operasjon for: ${button.dataset.appId}`);
        if (event.button !== 0) return;
        const icons = button.parentElement;
        const desktopRect = icons.getBoundingClientRect();
        const rect = button.getBoundingClientRect();
        const offsetX = event.clientX - rect.left;
        const offsetY = event.clientY - rect.top;
        let moved = false;

        const move = moveEvent => {
            moved = true;
                button.dataset.dragged = "true";
            // DEBUG: Logger flytting
            // console.log(`[DEBUG] Flytter ${button.dataset.appId} til ${moveEvent.clientX}, ${moveEvent.clientY}`);

            let newX = moveEvent.clientX - desktopRect.left - offsetX;
            let newY = moveEvent.clientY - desktopRect.top - offsetY;

            // Snapping: Rund av til nærmeste 20px for å hindre overlap og skape rutenett
            newX = Math.round(newX / 20) * 20;
            newY = Math.round(newY / 20) * 20;

            // Hold innenfor desktop-grensene
            const maxX = Math.max(0, desktopRect.width - button.offsetWidth);
            const maxY = Math.max(0, desktopRect.height - button.offsetHeight);

            button.style.left = `${Math.max(0, Math.min(newX, maxX))}px`;
            button.style.top = `${Math.max(0, Math.min(newY, maxY))}px`;
        };

        const stop = () => {
            // DEBUG: Stopper drag
            console.log(`[DEBUG] Stopper drag for: ${button.dataset.appId}, Flyttet: ${moved}`);
            window.removeEventListener("mousemove", move);
            window.removeEventListener("mouseup", stop);

            if (moved) {
                state.prefs.shortcuts[button.dataset.appId] = {
                    x: parseFloat(button.style.left) || 0,
                    y: parseFloat(button.style.top) || 0
        };
                savePreferences();
                console.log(`[DEBUG] Posisjon lagret for: ${button.dataset.appId}`);
    }
        };

        window.addEventListener("mousemove", move);
        window.addEventListener("mouseup", stop, { once: true });

        event.preventDefault();
    }
    function createLauncherEntry(app) {
        const launch = $("button", "os2-app-launch");
        launch.type = "button";
        const icon = $("span", "os2-icon-glyph", app.icon);
        const text = $("span");
        text.append(document.createTextNode(app.name), $("small", "", app.description));
        launch.append(icon, text);
        launch.addEventListener("click", () => {
            state.appMenu.classList.add("is-hidden");
            api.apps.launch(app.id);
        });
        return launch;
    }

    function createDesktop() {
        const desktop = $("main", "os2-desktop");
        desktop.setAttribute("aria-label", "MATS-OS desktop");
        const icons = $("div", "os2-desktop-icons");
        for (const app of state.apps.values()) icons.append(createDesktopShortcut(app, icons.children.length));
        const taskbar = $("nav", "os2-taskbar");
        taskbar.setAttribute("aria-label", "Taskbar");
        const start = $("button", "os2-start-button", "M");
        start.type = "button";
        start.title = "Applications";
        start.setAttribute("aria-label", "Open application launcher");
        const spacer = $("div", "os2-task-spacer");
        const notifications = $("button", "os2-tray-button", "◉");
        notifications.type = "button";
        notifications.title = "Notifications";
        notifications.setAttribute("aria-label", "Open notification center");
        const clock = $("time", "os2-clock");
        const exit = $("button", "os2-exit-button", "Exit");
            exit.type = "button";
        exit.addEventListener("click", shutdown, { signal: state.abort.signal });
        taskbar.append(start, spacer, notifications, clock, exit);

        const menu = $("section", "os2-popover os2-start-menu is-hidden");
        menu.setAttribute("aria-label", "Application launcher");
        const menuHeading = $("h2", "", "MATS-OS 2.0");
        const appList = $("div", "os2-app-list");
        for (const app of state.apps.values()) appList.append(createLauncherEntry(app));
        menu.append(menuHeading, appList);

        const notificationCenter = $("section", "os2-popover os2-notification-center is-hidden");
        notificationCenter.setAttribute("aria-label", "Notification center");
        const status = $("span", "os2-tray-button", state.backend.connected ? "Online" : "Offline");
        status.setAttribute("aria-label", `Backend ${state.backend.connected ? "connected" : "unavailable"}`);
        taskbar.insertBefore(status, notifications);
        start.addEventListener("click", () => {
            menu.classList.toggle("is-hidden");
            notificationCenter.classList.add("is-hidden");
        }, { signal: state.abort.signal });
        notifications.addEventListener("click", () => {
            notificationCenter.classList.toggle("is-hidden");
            menu.classList.add("is-hidden");
        }, { signal: state.abort.signal });

        state.desktop = desktop;
        state.taskbar = taskbar;
        state.appMenu = menu;
        state.notificationCenter = notificationCenter;
        const toastStack = $("div", "os2-toast-stack");
        toastStack.setAttribute("aria-live", "polite");
        desktop.append(icons, taskbar, menu, notificationCenter, toastStack);
        state.toastStack = toastStack;
        state.shell.append(desktop);
        const updateClock = () => {
            clock.dateTime = new Date().toISOString();
            clock.textContent = new Date().toLocaleString([], { weekday: "short", hour: "2-digit", minute: "2-digit" });
        };
        updateClock();
        state.timers.add(setInterval(updateClock, 30000));

        desktop.addEventListener("contextmenu", event => {
            if (event.target.closest(".os2-window, .os2-desktop-icon, .os2-taskbar, .os2-popover")) return;
            event.preventDefault();
            showDesktopContextMenu(event.clientX, event.clientY);
        }, { signal: state.abort.signal });
        desktop.addEventListener("pointerdown", event => {
            if (!event.target.closest(".os2-popover") && !event.target.closest(".os2-start-button")) menu.classList.add("is-hidden");
            if (!event.target.closest(".os2-notification-center") && !event.target.closest(".os2-tray-button")) notificationCenter.classList.add("is-hidden");
        }, { signal: state.abort.signal });
        window.addEventListener("resize", () => {
            for (const record of state.windows.values()) {
                if (record.maximized) {
                    record.element.style.top = `${workArea().top}px`;
                    record.element.style.height = `${workArea().height}px`;
                } else constrainWindow(record);
    }
        }, { signal: state.abort.signal });

        applyPreferences();
        renderNotifications();
    }

    function showDesktopContextMenu(x, y) {
        state.shell.querySelector(".os2-app-context")?.remove();
        const menu = $("div", "os2-app-context");
        menu.setAttribute("role", "menu");
        const launch = $("button", "", "Open application launcher");
        const refresh = $("button", "", "Refresh desktop layout");
        launch.type = refresh.type = "button";
        launch.addEventListener("click", () => {
            state.appMenu.classList.remove("is-hidden");
            menu.remove();
        }, { once: true });
        refresh.addEventListener("click", () => {
            state.prefs.shortcuts = {};
            savePreferences();
            state.desktop.querySelectorAll(".os2-desktop-icon").forEach((icon, index) => {
                icon.style.left = "0px";
                icon.style.top = `${index * 82}px`;
            });
            menu.remove();
        }, { once: true });
        menu.append(launch, refresh);
        const rect = state.desktop.getBoundingClientRect();
        menu.style.left = `${Math.min(x - rect.left, rect.width - 185)}px`;
        menu.style.top = `${Math.min(y - rect.top, rect.height - 90)}px`;
        state.desktop.append(menu);
        const close = event => {
            if (!menu.contains(event.target)) {
                menu.remove();
                state.shell.removeEventListener("pointerdown", close);
            }
        };
        state.shell.addEventListener("pointerdown", close);
    }

    function createBootView() {
        const overlay = $("section", "os2-boot");
        overlay.setAttribute("role", "status");
        const card = $("div", "os2-boot-card");
        const logo = $("div", "os2-boot-logo", "M");
        const title = $("h1", "", "MATS-OS");
        const subtitle = $("p", "os2-boot-subtitle", "BROWSER DESKTOP ENVIRONMENT");
        const status = $("div", "os2-boot-status", "MATS-OS BOOT SEQUENCE");
        const track = $("div", "os2-boot-track");
        const progress = $("div", "os2-boot-progress");
        track.append(progress);
        card.append(logo, title, subtitle, status, track);
        overlay.append(card);
        return { overlay, status, progress, card };
    }

    const sleep = milliseconds => new Promise(resolve => setTimeout(resolve, milliseconds));

    async function boot() {
        console.log("[DEBUG:BOOT] Starter system-boot sequence...");
        if (state.booting || state.active) return;
        state.booting = true;
        state.abort = new AbortController();
        const startButton = document.getElementById("os2-launch");
        if (startButton) startButton.disabled = true;
        const shell = $("div");
        shell.id = "mats-os-shell";
        const view = createBootView();
        shell.append(view.overlay);
        document.body.append(shell);
        state.shell = shell;
        state.boot = view;
        state.prefs = defaultPreferences();
        const stages = [
            ["LOADING DESKTOP ENGINE…", () => { state.sessionStartedAt = Date.now(); }],
            ["REGISTERING APPLICATIONS…", () => {
                appDefinitions().forEach(definition => {
                    if (!state.apps.has(definition.id)) registerApp(definition);
                });
            }],
            ["INITIALIZING WINDOW MANAGER…", () => { createDesktop(); }],
            ["RESTORING USER PREFERENCES…", () => loadPreferences()],
            ["INITIALIZING STORAGE…", async () => { await openFileDatabase(); await virtualFiles.initialize(); }],
            ["CHECKING BACKEND API…", async () => {
                const timeout = new AbortController();
                const timer = setTimeout(() => timeout.abort(), 3500);
                try {
                    await backendCheck(timeout.signal);
                } finally {
                    clearTimeout(timer);
        }
                state.taskbar.querySelector('[aria-label^="Backend"]')?.replaceChildren(document.createTextNode(state.backend.connected ? "Online" : "Offline"));
            }],
            ["STARTING SYSTEM SERVICES…", () => { state.active = true; }]
        ];
        try {
            for (let index = 0; index < stages.length; index += 1) {
                const [message, run] = stages[index];
                console.log(`[DEBUG:BOOT] Kjører stadium ${index + 1}: ${message}`);
                view.status.textContent = message;
                await run();
                view.progress.style.width = `${Math.round(((index + 1) / stages.length) * 100)}%`;
                await sleep(220);
            }
            view.status.textContent = "ENVIRONMENT READY.";
            await sleep(220);
            view.overlay.style.opacity = "0";
            view.overlay.style.transition = "opacity .45s ease";
            await sleep(460);
            view.overlay.remove();
            state.booting = false;
            state.active = true;
            updateTaskbar();
            console.log("[DEBUG:BOOT] Boot fullført, systemet er aktivt.");
            emit("system:ready", { version: VERSION, backend: { ...state.backend } });
            log("info", "MATS-OS desktop is ready", { version: VERSION });
            if (!state.backend.connected) {
                createNotification({ title: "Backend unavailable", message: "The desktop is running offline. Server-backed features may be unavailable.", type: "warning" });
            }
        } catch (error) {
            console.error("[DEBUG:BOOT] FATAL FEIL under boot:", error);
            const failedComponent = view.status.textContent;
            log("error", "Desktop startup failed", error instanceof Error ? error.message : String(error));
            emit("system:error", { component: failedComponent, message: error.message });
            await cleanRuntime(false);
            state.shell = shell;
            state.boot = view;
            shell.replaceChildren(view.overlay);
            view.status.textContent = "STARTUP FAILED.";
            view.progress.style.background = "#ff8585";
            const errorBox = $("div", "os2-boot-error");
            errorBox.setAttribute("role", "alert");
            errorBox.append($("p", "", `Could not initialize ${failedComponent.toLowerCase().replace("…", "").replace(".", "")}: ${error.message}`));
            const retry = $("button", "", "Retry startup");
            retry.type = "button";
            retry.addEventListener("click", () => {
                shell.remove();
                state.shell = null;
                state.booting = false;
                startSession();
            }, { once: true });
            const exit = $("button", "", "Return to landing page");
            exit.type = "button";
            exit.addEventListener("click", shutdown, { once: true });
            errorBox.append(retry, exit);
            view.card.append(errorBox);
            state.booting = false;
            if (startButton) startButton.disabled = false;
        }
    }

    async function cleanRuntime(removeShell = true) {
        if (state.abort) state.abort.abort();
        state.timers.forEach(timer => {
            clearTimeout(timer);
            clearInterval(timer);
        });
        state.timers.clear();
        for (const instanceId of [...state.running.keys()]) closeInstance(instanceId);
        state.notifications = [];
        state.active = false;
        state.booting = false;
        if (state.db) {
            state.db.close();
            state.db = null;
        }
        state.windows.clear();
        state.running.clear();
        state.desktop = null;
        state.taskbar = null;
        state.appMenu = null;
        state.notificationCenter = null;
        state.toastStack = null;
        state.focus = null;
        emit("system:stopped", { version: VERSION });
        state.eventHistory = [];
        state.listeners.clear();
        if (removeShell && state.shell) state.shell.remove();
        if (removeShell) state.shell = null;
    }

    async function shutdown() {
        if (!state.shell) return;
        await cleanRuntime(true);
        const launch = document.getElementById("os2-launch");
        if (launch) launch.disabled = false;
        if (launch) launch.focus();
    }

    function startSession() {
        if (state.active || state.booting) return;
        boot();
    }

    const launchButton = document.getElementById("os2-launch");
    if (launchButton) launchButton.addEventListener("click", startSession);

    Object.defineProperty(window, "MatsOS", { configurable: true, enumerable: false, value: api });
})();

