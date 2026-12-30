# Implementierungsplan: Story 48 – Konfigurierbarer Basispfad

## Ausgangslage und Entscheidungen

- `APP_BASE_PATH` wird zur Laufzeit gelesen; der Default ist ein leerer Basispfad und damit der bisherige Betrieb unter `/`.
- Der vorhandene Axum-Router bleibt intern unverändert und wird bei einem nicht leeren Basispfad vollständig darunter verschachtelt. Dadurch sind auch `/static`, `/health` und die E2E-Test-Endpunkte abgedeckt.
- `/rezepte/` ist der kanonische Einstieg. Das nackte `/rezepte` wird dorthin weitergeleitet.
- Askama-Templates erhalten den normalisierten Basispfad und stellen ihm application-eigene absolute URLs genau einmal voran. Filter-Builder und gespeicherte Filter bleiben intern query-/pfadbasiert ohne Basispfad.
- Redirects werden zentral über eine URL-Hilfsfunktion aus `Config` erzeugt.
- Der Reverse Proxy muss `/rezepte` unverändert weiterreichen. HTML-Umschreibung mit `sub_filter` und `proxy_redirect` ist nicht vorgesehen.
- Vom Nutzer autorisierte Markdown-Inhalte werden nicht nachträglich umgeschrieben; die Story betrifft die von der Anwendung erzeugten URLs.

## Technische Schritte

### Schritt 1: Konfiguration und URL-Erzeugung (TDD)
- [ ] Unit-Tests in `src/config.rs` zuerst rot schreiben für Default, `/`, fehlende führende Slashes, abschließende Slashes, verschachtelte Pfade und `app_url` mit Query-Parametern.
- [ ] `Config` in `src/config.rs` um `pub app_base_path: String` erweitern und `APP_BASE_PATH` beim Start lesen.
- [ ] Normalisierung auf entweder `""` oder einen Pfad mit führendem und ohne abschließenden `/` implementieren.
- [ ] Ungültige Werte mit Query/Fragment beim Anwendungsstart in `src/main.rs` kontrolliert als Konfigurationsfehler ablehnen, ohne Panic.
- [ ] Eine Hilfsfunktion wie `config.app_url("/recipes/42?success=1")` für Redirects ergänzen und mit Unit-Tests absichern.
- [ ] Die bestehende `Config`-Literal-Erzeugung in `src/vision.rs` und betroffene Tests anpassen.

### Schritt 2: Routing unter dem Basispfad (TDD)
- [ ] In `tests/base_path.rs` zunächst rote Integrationstests für `/rezepte/`, `/rezepte`, `/rezepte/health`, eine Detail-Deep-URL mit Query und ein statisches Asset schreiben.
- [ ] Zusätzlich sicherstellen, dass im Präfixbetrieb die bisherigen Root-Routen nicht mehr die Anwendung ausliefern.
- [ ] In `src/routes/mod.rs` den vorhandenen Router bei leerem Basispfad unverändert zurückgeben.
- [ ] Bei nicht leerem Basispfad den kompletten Router unter dem Präfix verschachteln und `/rezepte` auf `/rezepte/` weiterleiten; Query-Parameter bleiben erhalten.
- [ ] Die Axum-Sonderfälle für `/` und abschließende Slashes durch die Integrationstests verifizieren, statt Routen einzeln umzuschreiben.

### Schritt 3: Template-Kontext und Handler (TDD)
- [ ] Integrationstests für gerenderte Navigation, Assets, Formulare, HTMX-Attribute, Filter-URLs und Inline-JavaScript zunächst rot schreiben.
- [ ] In `src/templates.rs` allen elf Askama-Template-Structs ein `base_path` geben; `RecipeFormTemplate::new` beziehungsweise `Default` so anpassen, dass kein Handler versehentlich ohne Präfix rendert.
- [ ] In `src/routes/recipes.rs`, `src/routes/heute.rs` und `src/routes/wochenvorschau.rs` `State<Arc<Config>>` ergänzen und `base_path` an jeden Template-Konstruktionsort übergeben.
- [ ] Die vorhandenen `AppState`/`FromRef`-Implementierungen wiederverwenden; kein paralleler Konfigurationszustand einführen.

### Schritt 4: Sämtliche application-eigenen URLs (TDD)
- [ ] In `templates/base.html`, `index.html`, `heute.html`, `wochenvorschau.html` und `error/not_found.html` Links, Assets und Navigation mit `base_path` versehen.
- [ ] In `templates/recipes/` sämtliche Formularaktionen, Detail-/Bearbeiten-/Löschlinks, Foto-Upload-, Dubletten- und Merge-URLs sowie HTMX-Partials anpassen.
- [ ] Dynamische Filter- und Saved-Filter-URLs genau einmal beim Rendern präfixieren; die Rust-Builder und gespeicherten Query-Strings nicht doppelt präfixieren.
- [ ] Inline-JavaScript in Formular, Löschbestätigung, Merge und Listenfiltern auf dieselben präfixierten URLs umstellen.
- [ ] Mit Integrationstests sowohl präfixierte Ausgaben als auch unveränderte Root-Ausgaben und das Fehlen von `/rezepte/rezepte` prüfen.

### Schritt 5: Redirects und Abläufe (TDD)
- [ ] In `src/routes/recipes.rs` alle Redirects für Create, Update, Delete, Saved Filters und Merge über `Config::app_url` erzeugen.
- [ ] Integrationstests für alle Redirect-Familien einschließlich Query-Parametern und Nicht-HTMX-Fallbacks schreiben.
- [ ] CRUD, Suche/Filter, Deep Links, Dublettenprüfung und Abläufe ohne JavaScript unter `/rezepte` mit Rust-Integrationstests absichern.
- [ ] Bestehende Root-Integrationstests unverändert im erwarteten URL-Verhalten halten und ihre Konfiguration hermetisch auf einen leeren Basispfad setzen.

### Schritt 6: Playwright für Root und Präfix
- [ ] `playwright.base-path.config.ts` mit eigener App auf Port `8082`, separater SQLite-Datei, `APP_BASE_PATH=/rezepte` und Readiness unter `/rezepte/health` ergänzen.
- [ ] `tests/e2e-base-path/base-path.spec.ts` mit deutschen Given/When/Then-Kommentaren erstellen:
  - Test 1: `/rezepte/` lädt Liste, CSS, JS und Bilder erfolgreich unter dem Präfix.
  - Test 2: Navigation, Suche/Filter und Deep Link behalten Präfix und Query-Parameter.
  - Test 3: Rezept erstellen, bearbeiten und löschen einschließlich Redirects bleibt unter `/rezepte`.
  - Test 4: Kern-CRUD und Navigation funktionieren mit deaktiviertem JavaScript.
  - Test 5: Ein HTMX-Aufruf verwendet und lädt eine URL unter `/rezepte`.
- [ ] `package.json` so erweitern, dass `npm run test:e2e` die vorhandene Root-Suite und danach die neue Präfix-Suite ausführt; separate Skripte für beide Suiten bereitstellen.
- [ ] Die bestehende `playwright.config.ts` und ihre Root-Tests fachlich unverändert lassen.

### Schritt 7: Docker, Deployment und Dokumentation
- [ ] `pi/Dockerfile` um `APP_BASE_PATH` mit leerem Default ergänzen und den Healthcheck gegen `${APP_BASE_PATH}/health` ausführen.
- [ ] `pi/deploy_to_pi.sh` übergibt `APP_BASE_PATH` beim Containerstart, sodass ein Image für Root und Präfixbetrieb wiederverwendbar bleibt.
- [ ] `docs/product/architecture.md` um Konfiguration, URL-/Routing-Regeln, Testaufteilung und Reverse-Proxy-Anforderungen ergänzen.
- [ ] `pi/PI.md` um das Optionale `APP_BASE_PATH=/rezepte`, Neustart ohne Image-Neubau und eine nginx-Beispielkonfiguration ohne Pfad-Strippen ergänzen.

### Schritt 8: Qualitätssicherung und Abschluss
- [ ] `cargo fmt --check` ausführen.
- [ ] `cargo clippy --all-targets -- -D warnings` ausführen.
- [ ] `cargo test --all-targets` für Root und die neuen Präfix-Tests ausführen.
- [ ] `npm run test:e2e` für Root und Präfix ausführen; die aktuell fehlende Chromium-Systembibliothek `libglib-2.0.so.0` in dieser Sandbox als Umgebungseinschränkung dokumentieren, falls sie weiterhin blockiert.
- [ ] Alle application-eigenen absoluten URLs in `templates/` und `src/routes/` erneut per Suche auf fehlende Präfixbehandlung prüfen.
- [ ] Story-Status und Checklisten aktualisieren, Review durchführen und `review.md` erstellen.

## URL-Struktur

```text
APP_BASE_PATH="" oder "/":
GET  /                         → Rezeptliste (unverändert)
GET  /recipes/{id}?success=1   → Detail-Deep-Link (unverändert)
GET  /static/...               → Assets (unverändert)

APP_BASE_PATH="/rezepte":
GET  /rezepte                  → Redirect auf /rezepte/
GET  /rezepte/                 → Rezeptliste
GET  /rezepte/?q=pasta         → gefilterte Liste mit Deep Link
GET  /rezepte/recipes/{id}     → Detailansicht
POST /rezepte/recipes          → Rezept erstellen
GET  /rezepte/static/...       → Assets
GET  /rezepte/health           → Healthcheck
```

## Betroffene Dateien

- `src/config.rs`, `src/main.rs`, `src/vision.rs`
- `src/routes/mod.rs`, `src/routes/recipes.rs`, `src/routes/heute.rs`, `src/routes/wochenvorschau.rs`
- `src/templates.rs` und alle application-URLs enthaltenden Dateien unter `templates/`
- `tests/base_path.rs` sowie bestehende Rust-Integrationstest-Helfer
- `playwright.config.ts`, `playwright.base-path.config.ts`, `tests/e2e-base-path/`, `package.json`
- `pi/Dockerfile`, `pi/deploy_to_pi.sh`, `pi/PI.md`
- `docs/product/architecture.md`, `docs/48-konfigurierbarer-basispfad/story.md`, `review.md`

## Abhängigkeiten

- Keine fachliche Abhängigkeit zu anderen Stories.
- Vorhandene `AppState`- und `FromRef`-Implementierung für `Arc<Config>` wird wiederverwendet.
- Axum 0.8.9: `nest("")` und `nest("/")` sind unzulässig; das Verhalten mit abschließendem Slash wird explizit getestet.
- Für Playwright werden die bereits vorhandenen Browser und SQL-Seeds wiederverwendet.

## Test-Checkliste

- [ ] Unit-Tests: Normalisierung und URL-Erzeugung für Root und `/rezepte`.
- [ ] Integrationstests: Routing, Assets, Templates, HTMX, Deep Links und sämtliche Redirects in beiden Modi.
- [ ] E2E-Tests: vorhandene Root-Suite sowie vollständiger Präfix-Flow mit und ohne JavaScript.
- [ ] Manueller Test: Container mit demselben Image nacheinander mit `APP_BASE_PATH=` und `APP_BASE_PATH=/rezepte` starten.
- [ ] Manueller Test: Reverse Proxy reicht `/rezepte` unverändert durch; andere Pfade bleiben von der Rezepte-App unberührt.

## Offene Punkte

- Keine. Die bereits bekannten Umgebungseinschränkungen (Zig-Linker-Wrapper für Rust und fehlende Chromium-Systembibliotheken) betreffen nur die Ausführung in dieser Sandbox, nicht das Produktdesign.
