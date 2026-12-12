# MATS-OS

**MATS-OS** er en personlig nettside med et retro terminal-design. Prosjektet kombinerer statiske sider, en Rust/Actix-web backend, interaktive spill og en enkel publiseringsløsning for blogginnlegg.

Publisert versjon: [mats-os.onrender.com](https://mats-os.onrender.com/)

## Teknologi

- **Backend:** Rust og Actix-web
- **Frontend:** HTML, CSS og vanilla JavaScript
- **Sanntidskommunikasjon:** WebSockets og Actix
- **Bloggdata:** JSON lagret i `posts.json`
- **Markdown:** pulldown-cmark
- **Container:** Docker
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
│   ├── main.rs
│   └── loading_game.rs
├── posts.json
├── Cargo.toml
├── Cargo.lock
├── Dockerfile
├── render.yaml
└── README.md
```

## Kjøre lokalt

### Forutsetninger

- Rust og Cargo
- Git

### Start serveren

```bash
git clone https://github.com/Matsaune123/mats-os.git
cd mats-os

cargo run --release
```

Serveren bruker port `10000` som standard. For å velge en annen port:

```bash
PORT=3000 cargo run --release
```

Åpne deretter `http://localhost:3000`.

## Docker

Bygg og kjør containeren:

```bash
docker build -t mats-os .
docker run --rm -p 8080:8080 \
  -e PORT=8080 \
  mats-os
```

Åpne `http://localhost:8080`.

## Konfigurasjon

Miljøvariabler som brukes av serveren:

| Variabel | Beskrivelse | Standard |
|---|---|---|
| `PORT` | Port serveren binder seg til | `10000` |
| `ADMIN_USER` | Brukernavn for admin-login | Ikke satt |
| `ADMIN_PASS` | Passord for admin-login | Ikke satt |

Eksempel:

```bash
export ADMIN_USER="admin"
export ADMIN_PASS="velg-et-sikkert-passord"
export PORT=3000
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
| `/md/{filename}` | `GET` | Leser Markdown fra `public/md/` |
| `/ws/` | `WebSocket` | Sanntids-/spillkommunikasjon |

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
cargo build --release
```

Rust sin dokumentasjonsserver kan bygges og åpnes lokalt med:

```bash
cargo doc
cargo run --release
```

Dokumentasjonen blir eksponert via `/docs` når den finnes under `target/doc`.

## Om prosjektet

MATS-OS er utviklet og vedlikeholdt av Mats Vigestad Aune fra Volda, Norge.

- **GitHub:** [Matsaune123](https://github.com/Matsaune123)
- **E-post:** [Mats.v.aune@hotmail.com](mailto:Mats.v.aune@hotmail.com)
- **Nettside:** [mats-os.onrender.com](https://mats-os.onrender.com/)

## Lisens

Prosjektet er lisensiert under MIT-lisensen. Se [LICENSE](LICENSE) for detaljer.
