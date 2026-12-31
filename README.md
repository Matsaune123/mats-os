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

The existing `index.html` remains the site entry point. **Launch MATS-OS 2.0** loads the Rust/Dioxus WebAssembly desktop from `public/pkg/mats_os.js`; its desktop styles are defined in `src/desktop.rs`. The desktop is client-side and does not provide shell or filesystem access to the server. **Exit desktop** returns to the landing page.

The current desktop includes a calculator, settings, a Markdown editor, a simulated terminal, and informational System Status and File Explorer windows. System Status does not query the backend, and File Explorer is not implemented; it cannot access local-device or server files. No public `window.MatsOS` JavaScript API is currently exported.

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

Start backend-serveren lokalt:

```bash
cargo run --release --features backend
```

Bygg WASM-modulen for MATS-OS 2.0. `wasm-pack` lager JavaScript-modulen som siden laster fra `public/pkg/mats_os.js`; en vanlig `cargo build --target wasm32-unknown-unknown` lager ikke denne JavaScript-glue-koden.

På Windows med PowerShell:

```powershell
rustup target add wasm32-unknown-unknown
if ($LASTEXITCODE -ne 0) { throw "Rust target failed" }

cargo install wasm-pack --locked
if ($LASTEXITCODE -ne 0) { throw "wasm-pack install failed" }

wasm-pack build --target web --out-dir public/pkg --out-name mats_os
if ($LASTEXITCODE -ne 0) { throw "WASM build failed" }

if (-not (Test-Path "public/pkg/mats_os.js" -PathType Leaf)) {
    throw "JavaScript file missing"
}
if ((Get-Item "public/pkg/mats_os.js").Length -eq 0) {
    throw "JavaScript file is empty"
}

cargo build --release --features backend --bin mats_os_server
if ($LASTEXITCODE -ne 0) { throw "Backend build failed" }
```

Det er også mulig å bygge WASM-binærfila direkte med Cargo:

```bash
cargo build --target wasm32-unknown-unknown --release --no-default-features -p mats_os
```

Denne kommandoen erstatter ikke `wasm-pack build` når du vil kjøre desktop-modulen fra nettsiden.

Rust-dokumentasjonen kan bygges med `cargo doc` og åpnes fra `target/doc/mats_os/index.html`. Serveren har foreløpig ingen `/docs`-route.

## TODO og fremtidige forbedringer

- [ ] Sett inn en gyldig Google Maps/Places API-nøkkel i miljøkonfigurasjonen.
- [ ] Flytt Google API-nøkler fra `public/maps.html` og `public/places.html` til server-/miljøkonfigurasjon slik at nøkler ikke blir synlige i nettleseren.
- [ ] Legg til en backend-proxy for Google Places og Weather Maps hvis API-nøklene skal brukes i produksjon.
- [ ] Implementer funksjonell filutforsker i MATS-OS 2.0. Den må vise forhåndsbestemte filer eller backend-endepunkter, ikke lokale brukerfiler eller intern serverstruktur.
- [ ] Hold `highscores.json` på persistent lagring i Render eller erstatt filbasert lagring med en database.
- [ ] Legg til testing av alle API-endepunkter, inntastingsvalidering og innloggings-/økthåndtering.
- [ ] Legg til en web-rute for Rust-dokumentasjonen hvis den skal være tilgjengelig fra den publiserte nettsiden.
- [ ] Vurder HTTPS-beskyttede og miljøspesifikke admin-opplysninger i produksjon.
- [ ] Vurder å begrense eller autentisere scoreinnsending, siden høgscorebrukernavn foreløpig bare er identifikatorer og ikke kontoer.

## Om prosjektet

MATS-OS er utviklet og vedlikeholdt av Mats Vigestad Aune fra Volda, Norge.

- **GitHub:** [Matsaune123](https://github.com/Matsaune123)
- **E-post:** [Mats.v.aune@hotmail.com](mailto:Mats.v.aune@hotmail.com)
- **Nettside:** [mats-os.onrender.com](https://mats-os.onrender.com/)

## Lisens

Prosjektet er lisensiert under MIT-lisensen. Se [LICENSE](LICENSE) for detaljer.
