# Architecture Document - Rezepte

**Status:** In Progress  
**Letzte Aktualisierung:** 2026-12-30

---

## 1. Tech Stack Overview

### Backend
- **Sprache:** Rust
- **Web-Framework:** Axum (von Tokio-Entwicklern, modern, gute AI-Unterstützung)
- **Template-Engine:** Askama (Jinja2-ähnlich, compile-time type-safe)
- **Datenbank:** SQLite (eingebettet, einfach zu backupen)
- **ORM/Query Builder:** sqlx (compile-time checked queries)
- **Async Runtime:** Tokio

### Frontend
- **Ansatz:** Server-Side Rendering (SSR) mit minimalen Client-JS
- **Interaktivität:** HTMX (Hypermedia-Driven Architecture)
- **Styling:** CSS (kein Framework, einfache, responsive Gestaltung)
- **Icons:** Lucide oder Heroicons (SVG)

### Deployment
- **Container:** Docker
- **Target:** Raspberry Pi / NAS (ARM64)
- **Reverse Proxy:** Extern verwalteter nginx-Container auf dem Raspberry Pi

### Entwicklung
- **Build Tool:** cargo
- **Test Framework:** built-in + tokio-test
- **Linting:** clippy, rustfmt

---

## 2. Architektur-Prinzipien

### Hypermedia-Driven Architecture
- Kein API-Layer, keine JSON-Endpunkte für UI
- Server rendert HTML, HTMX tauscht Fragmente aus
- State-Management serverseitig in SQLite
- Formulare über normale POST-Requests

### Einfachheit vor Komplexität
- Keine Authentifizierung (LAN-only)
- Keine Sessions (stateless requests)
- Single-User-Perspektive (beide Partner = gleicher User)
- Last-write-wins bei Konflikten

### Performance
- SQLite mit WAL-Modus (Write-Ahead Logging)
- Connection Pooling (sqlx)
- Minimaler JavaScript-Overhead
- CSS statt schwerer Frameworks

---

## 2. Projektstruktur

*(Die Architektur-Prinzipien stehen oben unter Punkt 1)*

```
rezepte/
├── Cargo.toml              # Dependencies
├── pi/Dockerfile           # Multi-stage build für ARM64
├── src/
│   ├── main.rs            # Application entry, server setup
│   ├── lib.rs             # Module exports
│   ├── config.rs          # Konfiguration (DB-Pfad, Port)
│   ├── db.rs              # Database connection pool
│   ├── error.rs           # Error types und handling
│   ├── models/            # Datenstrukturen
│   │   ├── mod.rs
│   │   └── recipe.rs      # Recipe struct und DB-Methoden
│   ├── routes/            # HTTP Handlers
│   │   ├── mod.rs
│   │   ├── recipes.rs     # CRUD für Rezepte
│   │   ├── search.rs      # Suche und Filter
│   │   └── api.rs         # HTMX Endpoints (Partial-Views)
│   ├── templates/         # Askama Templates
│   │   ├── base.html      # Layout-Template
│   │   ├── recipes/
│   │   │   ├── list.html
│   │   │   ├── detail.html
│   │   │   ├── form.html
│   │   │   └── _recipe_row.html  # HTMX Partial
│   │   └── components/
│   │       ├── filters.html
│   │       └── search.html
│   └── static/            # CSS, JS, Assets
│       └── css/
│           └── app.css
├── migrations/            # sqlx migrations
│   └── 001_initial.sql
└── data/                  # SQLite DB (gitignored)
    └── .gitkeep
```

### Module-Struktur
- **main.rs:** Tokio Runtime, Server-Start, graceful shutdown
- **lib.rs:** Module-Exports für Tests
- **config.rs:** Umgebungsvariablen, Defaults (Port 8080)
- **db.rs:** Sqlx connection pool setup
- **models/recipe.rs:** Recipe struct, DB-Queries, Validierung
- **routes/:** Axum Router mit verschachtelten Sub-Routern

---

## 3. Datenmodell

### Datenbank-Schema (SQLite)

```sql
-- Migration: 001_initial.sql
CREATE TABLE recipes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    categories TEXT,           -- JSON-Array: '["Mittagessen","Party"]'
    ingredients TEXT,          -- Markdown
    instructions TEXT,         -- Markdown
    rating INTEGER CHECK (rating BETWEEN 1 AND 5),
    planned_date DATE,         -- Zukunft oder Vergangenheit
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- Index für schnelle Suche
CREATE INDEX idx_recipes_title ON recipes(title);
CREATE INDEX idx_recipes_planned_date ON recipes(planned_date);
```

### Rust Models

```rust
// src/models/recipe.rs
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use time::Date;

pub const VALID_CATEGORIES: &[&str] = &[
    "Mittagessen",
    "Brot",
    "Party", 
    "Kuchen",
    "Snacks"
];

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct Recipe {
    pub id: i64,
    pub title: String,
    pub categories: Vec<String>,  // JSON-Array parsed
    pub ingredients: Option<String>,
    pub instructions: Option<String>,
    pub rating: Option<i32>,
    pub planned_date: Option<Date>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateRecipe {
    pub title: String,
    pub categories: Vec<String>,
    pub ingredients: Option<String>,
    pub instructions: Option<String>,
    pub rating: Option<i32>,
    pub planned_date: Option<Date>,
}
```

### Validierung
- **Titel:** Required, max 255 Zeichen
- **Kategorien:** Müssen aus VALID_CATEGORIES stammen
- **Rating:** 1-5 Sterne oder NULL
- **Datum:** Beliebiges Datum (Vergangenheit oder Zukunft)

---

## 4. Routing & URL-Struktur

### DeepLink-fähige URLs

Alle Funktionen sind über eindeutige URLs erreichbar (Progressive Enhancement mit HTMX):

```
# Dashboard / Startseite
GET  /                     → Liste aller Rezepte (mit Filter)

# Rezept-Verwaltung (CRUD)
GET  /recipes             → Liste mit optionalen Query-Parametern
GET  /recipes?q=pasta     → Volltextsuche
GET  /recipes?category=Mittagessen&sort=date → Filter + Sortierung
GET  /recipes?filter=laenger-nicht-gemacht → "Länger nicht gemacht"
GET  /recipes/new         → Formular: Neues Rezept
POST /recipes             → Rezept erstellen
GET  /recipes/{id}        → Detail-Ansicht
GET  /recipes/{id}/edit   → Formular: Rezept bearbeiten
POST /recipes/{id}        → Rezept aktualisieren
POST /recipes/{id}/delete → Rezept löschen (mit Confirmation)

# Spezielle Ansichten
GET  /recipes?planned=next-7-days → Geplante Rezeite (Wochenplanung)
```

### Optionaler Basis-Pfad

`APP_BASE_PATH` erlaubt den Betrieb unter einem literalen Präfix wie `/rezepte`; standardmäßig bleibt die App unter `/` erreichbar. Werte mit Query, Fragment, leeren Segmenten, Axum-Capture-/Wildcard-Syntax (`{}`, `:`, `*`) oder Zeichen außerhalb der unkodierten ASCII-Pfadzeichen (einschließlich Leerzeichen, Nicht-ASCII und Prozentkodierung) werden vor dem Routerbau abgelehnt. Dadurch stimmen die gerenderten URLs mit den literalen Axum-Routen überein. Die internen Routen bleiben unprefixed und werden als genesteter Router unter dem Basis-Pfad registriert. `/rezepte` leitet query-erhaltend auf `/rezepte/` weiter. Templates, Redirects sowie Links für Assets, Formulare und HTMX erhalten das Präfix zentral. Basispfade in Inline-JavaScript werden mit Askamas JSON-Filter (`|json|safe`) serialisiert, damit HTML- und JavaScript-Sonderzeichen korrekt erhalten bleiben.

### Query-Parameter für Filter

| Parameter | Wert | Beschreibung |
|-----------|------|--------------|
| `q` | String | Volltextsuche (Titel, Zutaten, Anleitung) |
| `category` | Enum | Einzelne Kategorie filtern |
| `sort` | `title`, `date` | Sortierfeld |
| `order` | `asc`, `desc` | Sortierrichtung |
| `filter` | `laenger-nicht-gemacht` | "Länger nicht gemacht" |
| `planned` | `next-7-days` | Geplante Rezepte |

### HTMX Integration (optional)

HTMX wird für interaktive Verbesserungen eingesetzt, ohne die DeepLink-Struktur zu brechen:

- **Live-Suche:** `hx-get="/recipes" hx-trigger="keyup changed"`
- **Filter anwenden:** `hx-get="/recipes"` mit Query-Parametern
- **Löschen bestätigen:** `hx-confirm="Rezept wirklich löschen?"`

Die App funktioniert komplett ohne JavaScript (Form-Posts + Redirects).

---

## 5. Deployment & Docker

### Docker-Setup

`pi/Dockerfile` enthält einen Multi-Stage-Build für die Rezepte-App. Die Askama-Templates und SQLx-Migrationen werden beim Kompilieren eingebettet; zur Laufzeit werden das Binary und `src/static` benötigt. Das Runtime-Image enthält keinen nginx.

### Deployment-Kommandos

Der Build läuft auf dem Mac, das Deployment auf dem Raspberry Pi:

```bash
# Auf dem Mac: ARM64-Image bauen
pi/build.sh

# Image per SSH übertragen und nur die App auf dem Pi starten
pi/deploy_to_pi.sh

# Alternativ: nur App-Build und Deployment zusammen
pi/update_pi.sh
```

Der Transfer verwendet `docker save | gzip | ssh ... 'gunzip | docker load'`; eine Registry ist nicht erforderlich. Das Deployment startet die App mit Host-Netzwerk und der Bind-Adresse `127.0.0.1:8080` und mountet das vorhandene Verzeichnis `/home/<PI_USER>/rezepte/data` nach `/data`. Die Datenbank wird dabei nicht kopiert oder überschrieben. Der Reverse Proxy wird separat außerhalb dieses Repositories verwaltet.

Die vollständigen Variablen sind in `pi/PI.md` dokumentiert.

Für einen Basis-Pfad wie `/rezepte` wird `APP_BASE_PATH` beim Deployment übergeben; ein Image-Neubau ist dafür nicht nötig. Der Reverse Proxy reicht den Pfad einschließlich Präfix unverändert an die App weiter und entfernt ihn nicht. `scripts/healthcheck.sh` normalisiert akzeptierte Konfigurationswerte wie die Anwendung und ruft entsprechend `/health` ohne Präfix beziehungsweise `/rezepte/health` mit Präfix auf. Das Deployment quotet sämtliche SSH-Argumente zentral für die Remote-Shell, damit auch erlaubte Sonderzeichen im Basispfad unverändert und als einzelne Argumente ankommen. `PI_DOCKER` wird als Argumentvektor gelesen, sodass sowohl `docker` als auch dokumentierte Präfixe wie `sudo docker` funktionieren.

### Datenbank-Backup

**Backup vom Pi auf den Mac:**
```bash
pi/backup_db.sh
```

Das Skript liest standardmäßig `/home/<PI_USER>/rezepte/data/recipes.db` und schreibt eine Kopie nach `./backup`. Für ein konsistentes Backup bei laufender App sollte zusätzlich der SQLite-`.backup`-Mechanismus verwendet werden.

**Automatisches Backup (Cron):**
```bash
# Tägliches Backup um 3 Uhr
0 3 * * * sqlite3 /path/to/data/recipes.db ".backup /path/to/backups/recipes-$(date +\%Y\%m\%d).db"
```

### Konfiguration

**Umgebungsvariablen:**

| Variable | Default | Beschreibung |
|----------|---------|--------------|
| `DATABASE_URL` | `sqlite:data/recipes.db` lokal, `sqlite:/data/recipes.db` im Container | Pfad zur SQLite-Datei |
| `HOST` | `127.0.0.1` lokal und im Pi-Deployment | Bind-Adresse des HTTP-Servers |
| `PORT` | `8080` | Server-Port |
| `APP_BASE_PATH` | leer | Optionaler URL-Basis-Pfad, beispielsweise `/rezepte` |
| `RUST_LOG` | `info` | Logging-Level |
| `STATIC_DIR` | `src/static` | Pfad zu CSS/Assets |
| `TEMPLATE_DIR` | `src/templates` | Pfad zu Askama-Templates |

### Netzwerk-Zugriff

**LAN-Zugriff über den extern verwalteten Reverse Proxy:**
- Die App und der extern verwaltete nginx-Container verwenden auf dem Pi das Docker-Host-Netzwerk.
- Die App lauscht ausschließlich auf `127.0.0.1:8080`; ein direkter Zugriff über die Pi-Adresse auf Port 8080 ist nicht möglich.
- Der extern verwaltete nginx-Container lauscht auf Port 80 und leitet alle HTTP-Requests an `http://127.0.0.1:8080` weiter.
- Geräte im LAN erreichen die Anwendung über `http://<IP-des-Pi>/`.
- HTTPS-Terminierung und Custom Domains sind nicht Bestandteil der Rezepte-App.

---

## 6. Testing Strategy

### Unit Tests
- Rust built-in Test-Framework mit tokio-test
- Tests für Models, Services, Utilities
- Integration in `cargo test`

### UI Integration Tests
- **Framework:** Playwright (Node.js)
- **Testdaten:** SQL Seed-Skripte in `tests/seeds/`
- **Isolation:** Separate SQLite-Datenbank pro Test-Run via `TEST_DATABASE_URL`
- **App-Start:** Automatisch via Playwright `webServer` Config
- **Befehl:** `npm run test:e2e`
- **Root-Suite:** Die bestehenden Playwright-Tests laufen auf Port `8081` mit ausdrücklich leerem `APP_BASE_PATH` gegen `/`.
- **Prefix-Suite:** Eine separate Playwright-Suite startet auf Port `8082` mit eigener SQLite-Datei und `APP_BASE_PATH=/rezepte`; sie prüft Routing, Redirects sowie präfixierte Links, Assets, Formulare und HTMX-Attribute.

**Struktur:**
```
tests/
├── seeds/              # SQL-Dateien mit Testdaten
├── e2e/                # Playwright Root-Suite
├── e2e-base-path/      # Playwright Prefix-Suite
├── base_path.rs        # Rust-Integrationstests für beide Modi
└── docker_healthcheck.rs
playwright.config.ts
playwright.base-path.config.ts
scripts/healthcheck.sh
```

**Prozess:**
1. Playwright startet Rust-App mit `TEST_DATABASE_URL`
2. Vor jedem Test-File: DB wird geleert + Seeds geladen
3. Tests werden gegen laufende App ausgeführt
4. Bei Fehlern: Traces und Screenshots verfügbar

---

Das Architecture-Dokument ist nun vollständig!

