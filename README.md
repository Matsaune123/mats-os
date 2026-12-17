# MATS-OS

**MATS-OS** er en personlig nettside med et retro terminal-design. Prosjektet kombinerer statiske sider, en Rust/Actix-web backend, interaktive spill og en enkel publiseringsløsning for blogginnlegg.

Publisert versjon: [mats-os.onrender.com](https://mats-os.onrender.com/)

## Teknologi

- **Backend:** Rust og Actix-web
- **Frontend:** HTML, CSS, JavaScript og Rust/Dioxus via WebAssembly
- **Sanntidskommunikasjon:** WebSockets og Actix
- **Bloggdata:** JSON lagret i `posts.json`
- **Markdown:** pulldown-cmark
- **Hosting:** Render

## Sider

Prosjektet inneholder blant annet:

- Hjem og presentasjon
- Prosjektsider
- Blogg og administrasjonspanel
- Om meg
- Kart og steder
- Priser og bestillinger
- Flere nettspill
- Innhold levert fra Markdown-filer

## Prosjektstruktur

```text
mats-os/
├── public/
│   ├── css/
│   ├── js/
│   ├── md/
│   └── *.html
├── src/
│   ├── bin/
│   │   └── server.rs
│   ├── desktop.rs
│   ├── lib.rs
│   └── main.rs
├── posts.json
├── highscores.json (generated)
├── Cargo.toml
├── Cargo.lock
├── render.yaml
└── README.md
```

## Kjøre lokalt

### Forutsetninger

- Rust og Cargo
- Git
- `wasm32-unknown-unknown`-målet (`rustup target add wasm32-unknown-unknown`)
- `wasm-pack` for å bygge desktop-WASM

### Bygg desktop

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
wasm-pack build --target web --out-dir public/pkg
```

### Start serveren

```bash
git clone https://github.com/Matsaune123/mats-os.git
cd mats-os

cargo run --release --features backend --bin mats_os_server
```

Serveren bruker port `10000`. Åpne `http://localhost:10000`.

## Konfigurasjon

Miljøvariabler som brukes av serveren:

| Variabel | Beskrivelse | Standard |
|---|---|---|
| `ADMIN_USER` | Brukernavn for admin-login | Ikke satt |
| `ADMIN_PASS` | Passord for admin-login | Ikke satt |

Eksempel:

```bash
export ADMIN_USER="admin"
export ADMIN_PASS="velg-et-sikkert-passord"
```

`ADMIN_USER` og `ADMIN_PASS` må begge være satt for at admin-login skal være aktivert.

## API

Noen sentrale endepunkter:

| Endepunkt | Metode | Beskrivelse |
|---|---|---|
| `/api/login` | `POST` | Logger inn adminbrukeren |
| `/api/logout` | `POST` | Logger ut og fjerner øktcookie |
| `/api/checksession` | `GET` | Kontrollerer aktiv innlogging |
| `/api/posts` | `GET` | Returnerer blogginnlegg |
| `/api/newpost` | `POST` | Oppretter blogginnlegg, krever innlogging |
| `/api/loading/highscores` | `GET` | Returnerer topp 10 loading-game high scores |
| `/api/loading/highscores` | `POST` | Lagrer eller oppdaterer en brukers beste prosent |
| `/md/{filename}` | `GET` | Leser Markdown fra `public/md/` |
| `/ws/` | `WebSocket` | Sanntids-/spillkommunikasjon |

### Loading Simulator

The Loading Simulator keeps game progress in the browser's `localStorage`, separately for each browser profile. Progress survives reloads; the restart button resets it. High scores are cached in Actix memory and persisted to `highscores.json`. Each username keeps only its best percentage, and the leaderboard shows the top 10.

High-score usernames must be 3-20 ASCII letters, numbers, or underscores, start with a letter, and are matched case-insensitively. This is username-only identification, not account authentication: anyone can submit a score under any valid username, and scores are not protected against tampering. The JSON file must be on persistent storage if scores should survive host restarts or redeployments.

## MATS-OS 2.0 browser desktop

The existing `index.html` remains the site entry point. The desktop is not initialized until **Launch MATS-OS 2.0** is clicked; **Exit** closes its windows and returns to the still-loaded landing page. The desktop is a client-side environment and does not provide shell access to the Ubuntu server.

The vanilla JavaScript engine and its scoped styles live in `public/js/mats-os-v2.js` and `public/css/mats-os-v2.css`. Built-in applications are Settings, File Explorer, Calculator, System Monitor and Developer Console. Virtual files are stored in the browser using IndexedDB when available (with browser storage fallback); they are not server filesystem files. The monitor probes the existing `/api/checksession` endpoint. Server uptime and resource metrics are marked unavailable because the current Rust API does not expose them. The existing Actix routes and other website pages are unchanged.

### Public `MatsOS` API

The API is exposed as `window.MatsOS` when the landing page loads. Operations that create desktop windows or notifications require an active desktop session.

```js
MatsOS.window.open("calculator");             // launch/focus an application
MatsOS.window.close("calculator-1");          // close by instance ID (or app ID)
MatsOS.window.minimize("calculator-1");
MatsOS.window.maximize("calculator-1");
MatsOS.window.restore("calculator-1");
MatsOS.window.focus("calculator-1");

MatsOS.apps.register({                         // register an application
  id: "example", name: "Example", icon: "E", version: "1.0.0",
  description: "Example application",
  window: { width: 520, height: 360, minWidth: 300, minHeight: 220 },
  permissions: [],
  entrypoint: ({ MatsOS, instanceId, signal, notify }) => document.createElement("section")
});
MatsOS.apps.launch("calculator");
MatsOS.apps.close("calculator");               // closes every instance
MatsOS.apps.getRunning();                      // running instance summaries
MatsOS.apps.getInfo("calculator");             // metadata or null

const noticeId = MatsOS.notifications.create({
  title: "System", message: "Ready", type: "success", duration: 5000
});
MatsOS.notifications.dismiss(noticeId);
MatsOS.notifications.clear();
MatsOS.notifications.getAll();

MatsOS.storage.get("layout", {});              // values are JSON-serialized
MatsOS.storage.set("layout", { sidebar: true });
MatsOS.storage.remove("layout");
MatsOS.storage.clear();                        // clears MATS-OS preference keys only

const token = MatsOS.events.subscribe("app:launched", event => console.log(event));
MatsOS.events.emit("settings:updated", { key: "theme" });
MatsOS.events.unsubscribe(token);              // or unsubscribe(eventName, listener)

MatsOS.theme.getCurrent();
MatsOS.theme.set("dark");                      // "dark" or "light"
MatsOS.theme.getAvailable();
MatsOS.system.getVersion();
MatsOS.system.getStatus();                     // session, backend and storage status
MatsOS.system.getCapabilities();               // browser and existing backend capabilities
```

`entrypoint` must return a DOM `Node` and receives the shared API, instance ID, an abort signal, and a notification helper. App metadata includes the required unique `id`, `name`, `icon`, `version`, `description`, `window` dimensions, `entrypoint` and optional `category`, `permissions` and `multiple`; set `multiple: true` to allow multiple instances. Registered permissions are descriptive and do not grant backend access. The current backend exposes only its existing APIs; MATS-OS does not add privileged routes or arbitrary command execution.

## Blogg

Blogginnlegg lagres i `posts.json`. Nye innlegg kan opprettes gjennom administrasjonspanelet når adminbruker er konfigurert.

Innlegg har følgende struktur:

```json
{
  "id": 1,
  "title": "Tittel",
  "date": "2026-01-01",
  "timestamp": "1767225600",
  "content": "Innhold"
}
```

## Utvikling

Sjekk at prosjektet bygger:

```bash
cargo check
```

Bygg en produksjonsversjon:

```bash
cargo build --release --features backend --bin mats_os_server
```

Rust sin dokumentasjonsserver kan bygges og åpnes lokalt med:

```bash
cargo doc
cargo run --release --features backend --bin mats_os_server
```

Dokumentasjonen blir eksponert via `/docs` når den finnes under `target/doc`.

## Om prosjektet

MATS-OS er utviklet og vedlikeholdt av Mats Vigestad Aune fra Volda, Norge.

- **GitHub:** [Matsaune123](https://github.com/Matsaune123)
- **E-post:** [Mats.v.aune@hotmail.com](mailto:Mats.v.aune@hotmail.com)
- **Nettside:** [mats-os.onrender.com](https://mats-os.onrender.com/)

## Lisens

Prosjektet er lisensiert under MIT-lisensen. Se [LICENSE](LICENSE) for detaljer.
