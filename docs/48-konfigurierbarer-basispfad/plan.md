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
- [x] Unit-Tests in `src/config.rs` zuerst rot schreiben für Default, `/`, fehlende führende Slashes, abschließende Slashes, verschachtelte Pfade und `app_url` mit Query-Parametern.
- [x] `Config` in `src/config.rs` um `pub app_base_path: String` erweitern und `APP_BASE_PATH` beim Start lesen.
- [x] Normalisierung auf entweder `""` oder einen Pfad mit führendem und ohne abschließenden `/` implementieren.
- [x] Ungültige Werte mit Query/Fragment, leeren Segmenten, Axum-Capture-/Wildcard-Syntax oder nicht literalen beziehungsweise nicht-ASCII-Zeichen beim Anwendungsstart in `src/main.rs` kontrolliert als Konfigurationsfehler ablehnen, ohne Panic. Prozentkodierung wird ebenfalls abgelehnt, damit Browser-URLs und Axum-Routen übereinstimmen; `&` und `'` bleiben erlaubt.
- [x] Eine Hilfsfunktion wie `config.app_url("/recipes/42?success=1")` für Redirects ergänzen und mit Unit-Tests absichern.
- [x] Die bestehende `Config`-Literal-Erzeugung in `src/vision.rs` und betroffene Tests anpassen.

### Schritt 2: Routing unter dem Basispfad (TDD)
- [x] In `tests/base_path.rs` zunächst rote Integrationstests für `/rezepte/`, `/rezepte`, `/rezepte/health`, eine Detail-Deep-URL mit Query und ein statisches Asset schreiben.
- [x] Zusätzlich sicherstellen, dass im Präfixbetrieb die bisherigen Root-Routen nicht mehr die Anwendung ausliefern.
- [x] In `src/routes/mod.rs` den vorhandenen Router bei leerem Basispfad unverändert zurückgeben.
- [x] Bei nicht leerem Basispfad den kompletten Router unter dem Präfix verschachteln und `/rezepte` auf `/rezepte/` weiterleiten; Query-Parameter bleiben erhalten.
- [x] Die Axum-Sonderfälle für `/` und abschließende Slashes durch die Integrationstests verifizieren, statt Routen einzeln umzuschreiben.

### Schritt 3: Template-Kontext und Handler (TDD)
- [x] Integrationstests für gerenderte Navigation, Assets, Formulare, HTMX-Attribute, Filter-URLs und Inline-JavaScript zunächst rot schreiben.
- [x] In `src/templates.rs` allen elf Askama-Template-Structs ein `base_path` geben; `RecipeFormTemplate::new` beziehungsweise `Default` so anpassen, dass kein Handler versehentlich ohne Präfix rendert.
- [x] In `src/routes/recipes.rs`, `src/routes/heute.rs` und `src/routes/wochenvorschau.rs` `State<Arc<Config>>` ergänzen und `base_path` an jeden Template-Konstruktionsort übergeben.
- [x] Die vorhandenen `AppState`/`FromRef`-Implementierungen wiederverwenden; kein paralleler Konfigurationszustand einführen.

### Schritt 4: Sämtliche application-eigenen URLs (TDD)
- [x] In `templates/base.html`, `index.html`, `heute.html`, `wochenvorschau.html` und `error/not_found.html` Links, Assets und Navigation mit `base_path` versehen.
- [x] In `templates/recipes/` sämtliche Formularaktionen, Detail-/Bearbeiten-/Löschlinks, Foto-Upload-, Dubletten- und Merge-URLs sowie HTMX-Partials anpassen.
- [x] Dynamische Filter- und Saved-Filter-URLs genau einmal beim Rendern präfixieren; die Rust-Builder und gespeicherten Query-Strings nicht doppelt präfixieren.
- [x] Inline-JavaScript in Formular, Löschbestätigung, Merge und Listenfiltern auf dieselben präfixierten URLs umstellen.
- [x] Basispfade in Inline-JavaScript mit Askamas JSON-Filter (`|json|safe`) serialisieren; ein Regressionstest mit `&` und `'` verhindert nicht dekodierte HTML-Entities und ungültige JavaScript-Strings.
- [x] Mit Integrationstests sowohl präfixierte Ausgaben als auch unveränderte Root-Ausgaben und das Fehlen von `/rezepte/rezepte` prüfen.

### Schritt 5: Redirects und Abläufe (TDD)
- [x] In `src/routes/recipes.rs` alle Redirects für Create, Update, Delete, Saved Filters und Merge über `Config::app_url` erzeugen.
- [x] Integrationstests für alle Redirect-Familien einschließlich Query-Parametern und Nicht-HTMX-Fallbacks schreiben.
- [x] CRUD, Suche/Filter, Deep Links, Dublettenprüfung und Abläufe ohne JavaScript unter `/rezepte` mit Rust-Integrationstests absichern.
- [x] Bestehende Root-Integrationstests unverändert im erwarteten URL-Verhalten halten und ihre Konfiguration hermetisch auf einen leeren Basispfad setzen.

### Schritt 6: Playwright für Root und Präfix
- [x] `playwright.base-path.config.ts` mit eigener App auf Port `8082`, separater SQLite-Datei, `APP_BASE_PATH=/rezepte` und Readiness unter `/rezepte/health` ergänzen.
- [x] `tests/e2e-base-path/base-path.spec.ts` mit deutschen Given/When/Then-Kommentaren erstellen:
  - Test 1: `/rezepte/` lädt Liste, CSS, JS und Bilder erfolgreich unter dem Präfix.
  - Test 2: Navigation, Suche/Filter und Deep Link behalten Präfix und Query-Parameter.
  - Test 3: Rezept erstellen, bearbeiten und löschen einschließlich Redirects bleibt unter `/rezepte`.
  - Test 4: Kern-CRUD und Navigation funktionieren mit deaktiviertem JavaScript.
  - Test 5: Ein HTMX-Aufruf verwendet und lädt eine URL unter `/rezepte`.
- [x] `package.json` so erweitern, dass `npm run test:e2e` die vorhandene Root-Suite und danach die neue Präfix-Suite ausführt; separate Skripte für beide Suiten bereitstellen.
- [x] Die bestehende `playwright.config.ts` weiterhin ausdrücklich mit leerem `APP_BASE_PATH` starten und die fachlichen Root-URLs unverändert lassen.
- [x] Die mobile Overflow-Ursache ohne globales `overflow-x: hidden` beheben: Header umbrechen, geschlossene Tooltips/Menüs mit `display: none` layoutneutral stellen und geöffnete Tooltips per JavaScript auf den Viewport begrenzen.
- [x] Die mobilen 390px- und 44px-Assertions erhalten und deterministische Tests für Tooltips an beiden Viewport-Rändern sowie das geschlossene/geöffnete Hamburger-Menü ergänzen.
- [ ] Die mobile Overflow- und Tooltip-Prüfung sowie die Root- und Präfix-Suites in einer browserfähigen Umgebung ausführen; in dieser Sandbox blockieren fehlende Chromium-Systembibliotheken die Ausführung.

### Schritt 7: Docker, Deployment und Dokumentation
- [x] `pi/Dockerfile` um `APP_BASE_PATH` mit leerem Default ergänzen und `scripts/healthcheck.sh` einbinden; das Skript normalisiert akzeptierte Werte wie `Config` und ruft `${APP_BASE_PATH}/health` auf.
- [x] `pi/deploy_to_pi.sh` übergibt `APP_BASE_PATH` beim Containerstart, sodass ein Image für Root und Präfixbetrieb wiederverwendbar bleibt. Sämtliche SSH-Argumente werden zentral für die Remote-Shell gequotet; auch der Image-Transfer und die übrigen Remote-Aufrufe verwenden diese sichere Argumentübergabe. `PI_DOCKER` wird als Argumentvektor gelesen, damit die dokumentierten Werte `docker` und `sudo docker` beide funktionieren.
- [x] `docs/product/architecture.md` um Konfiguration, URL-/Routing-Regeln, Testaufteilung und Reverse-Proxy-Anforderungen ergänzen.
- [x] `pi/PI.md` um das Optionale `APP_BASE_PATH=/rezepte`, Neustart ohne Image-Neubau und eine nginx-Beispielkonfiguration ohne Pfad-Strippen ergänzen.

### Schritt 8: Qualitätssicherung und Abschluss
- [x] `cargo fmt --check` ausführen.
- [x] `cargo clippy --all-targets -- -D warnings` ausführen.
- [x] `cargo test --all-targets` für Root und die neuen Präfix-Tests ausführen (436 Tests in 23 Suites).
- [x] Die JSON-Serialisierung mit einem zunächst roten Regressionstest für `/rezepte&archiv's` absichern und sechs real gerenderte Inline-Skripte mit Node `--check` prüfen.
- [x] Die Ablehnung von Leerzeichen, Nicht-ASCII, Prozentkodierung und weiteren nicht literalen Pfadzeichen mit einem zunächst roten Unit-Test absichern; 15 ungültige Werte real beim Start mit Exit 1 und ohne Panic prüfen.
- [x] Die SSH-Deployment-Übergabe mit zunächst roten Integrationstests absichern; Root, `/rezepte` sowie Pfade mit `&`, `'`, Klammern, Semikolon und Dollarzeichen kommen als unveränderte Einzelargumente am Remote-Docker an. Ein zweiter Regressionstest sichert das dokumentierte `PI_DOCKER='sudo docker'` für Load und Run ab.
- [ ] `npm run test:e2e` für Root und Präfix ausführen; aktuell durch fehlende Chromium-Systembibliotheken (`libglib-2.0.so.0` und weitere) in dieser Sandbox blockiert. Die statische Testerkennung ist kein Ersatz für den Browser-Lauf.
- [x] Alle application-eigenen absoluten URLs in `templates/` und `src/routes/` erneut per Suche auf fehlende Präfixbehandlung prüfen.
- [x] Story-Status und Checklisten aktualisieren, Review durchführen und `review.md` erstellen.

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

- `Cargo.toml`, `src/config.rs`, `src/main.rs`, `src/vision.rs`
- `src/routes/mod.rs`, `src/routes/recipes.rs`, `src/routes/heute.rs`, `src/routes/wochenvorschau.rs`
- `src/templates.rs`, `src/static/css/app.css` und alle application-URLs enthaltenden Dateien unter `templates/`
- `tests/base_path.rs`, `tests/docker_healthcheck.rs`, `tests/deploy_to_pi.rs`, `tests/e2e/responsive-layout.spec.ts` sowie bestehende Rust-Integrationstest-Helfer
- `playwright.config.ts`, `playwright.base-path.config.ts`, `tests/e2e-base-path/`, `package.json`
- `pi/Dockerfile`, `pi/deploy_to_pi.sh`, `pi/PI.md`, `scripts/healthcheck.sh`
- `docs/product/architecture.md`, `docs/48-konfigurierbarer-basispfad/story.md`, `review.md`

## Abhängigkeiten

- Keine fachliche Abhängigkeit zu anderen Stories.
- Vorhandene `AppState`- und `FromRef`-Implementierung für `Arc<Config>` wird wiederverwendet.
- Axum 0.8.9: `nest("")` und `nest("/")` sind unzulässig; das Verhalten mit abschließendem Slash wird explizit getestet.
- Für Playwright werden die bereits vorhandenen Browser und SQL-Seeds wiederverwendet.

## Test-Checkliste

- [x] Unit-Tests: Normalisierung und URL-Erzeugung für Root und `/rezepte`.
- [x] Integrationstests: Routing, Assets, Templates, HTMX, Deep Links und sämtliche Redirects in beiden Modi.
- [x] E2E-Tests geschrieben: vorhandene Root-Suite, mobiler Tooltip-Regressionstest sowie vollständiger Präfix-Flow mit und ohne JavaScript.
- [ ] E2E-Tests ausgeführt: Root- und Präfix-Suite sowie mobile Overflow-Prüfung in einer browserfähigen Umgebung.
- [ ] Manueller Test: Container mit demselben Image nacheinander mit `APP_BASE_PATH=` und `APP_BASE_PATH=/rezepte` starten; Image-Build ist in dieser Sandbox durch die Netzwerkpolicy für `deb.debian.org` blockiert.
- [ ] Manueller Test: Reverse Proxy reicht `/rezepte` unverändert durch; andere Pfade bleiben von der Rezepte-App unberührt.

## Offene Punkte

- Browser-Verifikation der Root-/Präfix-Suites und des mobilen Overflow-Fixes in einer Umgebung mit den benötigten Chromium-Systembibliotheken nachholen.
- Docker-Image-/Container-Test (einschließlich ARM64) und manuellen Reverse-Proxy-Test nachholen, sobald Netzwerkszugriff beziehungsweise Zielumgebung verfügbar sind.
- Die Rust-Prüfungen sind grün; die genannten Umgebungseinschränkungen betreffen nur die noch ausstehende Browser- und Container-Verifikation, nicht das Produktdesign.
