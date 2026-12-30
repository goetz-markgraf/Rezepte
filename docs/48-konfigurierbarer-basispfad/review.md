# Review: Story 48 – Konfigurierbarer Basispfad

**Review-Datum:** 2026-12-30

**Story-Status:** Implementiert – Browser- und Docker-Verifikation ausstehend

---

## Zusammenfassung

Die Anwendung kann zur Laufzeit mit `APP_BASE_PATH` unter `/` oder einem literalen Präfix wie `/rezepte` starten. Routing, Templates, Assets, Formulare, HTMX, Inline-JavaScript, Filter und Redirects wurden auf den Präfix umgestellt; gespeicherte Filter und Filter-Builder bleiben unpräfixiert. Der mobile Overflow-Fix macht geschlossene Tooltips/Menüs layoutneutral, bricht den Header um und begrenzt geöffnete Tooltips auf den Viewport.

Alle Rust-Prüfungen sind grün: 436 Tests in 23 Suites, Build, Check, Clippy und Formatierung. Die Endabnahme ist noch nicht möglich, weil Chromium wegen fehlender Systembibliotheken nicht startet und der Docker-Build durch die Netzwerkpolicy blockiert wird.

---

## Prüfung gegen den Plan

| Schritt | Status | Bemerkung |
|---------|--------|-----------|
| 1. Konfiguration und URL-Erzeugung | ✅ | Normalisierung, `app_url` und Validierung implementiert. Capture-/Wildcard-Syntax sowie nicht literale/nicht-ASCII-Zeichen wurden nach Review-Befunden per roten/grünen Unit-Tests ergänzt; 15 ungültige Startwerte enden kontrolliert ohne Panic. |
| 2. Routing unter dem Basispfad | ✅ | Root- und Präfix-Routing, kanonischer Redirect mit Query sowie Assets/Health sind durch Integrationstests abgedeckt. |
| 3. Template-Kontext und Handler | ✅ | Alle Template-Kontexte erhalten `base_path`; die vorhandenen State-/FromRef-Strukturen werden wiederverwendet. |
| 4. Application-eigene URLs | ✅ | Statischer URL-Audit ohne fehlende oder doppelte Präfixe; Inline-JavaScript ist JSON-serialisiert. Markdown-Inhalte und gespeicherte Query-Strings bleiben unverändert. |
| 5. Redirects und Abläufe | ✅ | CRUD, Saved Filters, Merge, Suche/Filter, Deep Links und HTMX-Fragmente sind mit Rust-Tests abgedeckt. |
| 6. Playwright und mobiles Layout | ⚠️ | Root-/Präfix-Tests sowie deterministische Mobile-Regressionstests sind geschrieben und werden entdeckt. Browser-Ausführung und Layout-Messung sind blockiert. |
| 7. Docker, Deployment und Dokumentation | ⚠️ | Dockerfile, Deployment, Healthcheck, Architektur und nginx-Doku sind aktualisiert. Image-, ARM64-, Container- und Proxy-Lauf stehen aus. |
| 8. Qualitätssicherung und Abschluss | ⚠️ | Rust und statische Prüfungen sind grün; E2E- und Docker-Verifikation bleiben offene Abschlusspunkte. |

---

## Prüfung gegen Akzeptanzkriterien

| Kriterium | Status | Bemerkung |
|-----------|--------|-----------|
| **K1: Betrieb unter `/` bleibt unverändert** | ✅ | Root-Integrationstests und sämtliche bestehenden Rust-Tests bestehen mit ausdrücklich leerem Basispfad. Die Root-Browser-Suite ist noch auszuführen. |
| **K2: `/rezepte/` liefert Liste und Assets unter dem Präfix** | ✅ | Rust-Integrationstests bestätigen HTML, CSS und Health unter `/rezepte`; reale HTTP-Aufrufe bestätigen den präfixierten Healthcheck. Das Laden aller Assets im Browser steht noch aus. |
| **K3: Navigation, Suche, Filter, CRUD, HTMX und Redirects bleiben im Präfix** | ⚠️ | Rust-Tests und URL-Audit sind erfolgreich; die vollständigen Browser-Flows einschließlich HTMX konnten nicht gestartet werden. |
| **K4: Deep Links behalten Präfix und Query-Parameter** | ✅ | Detail-/Filter-Deep-Links und der Redirect von `/rezepte?q=...` nach `/rezepte/?q=...` sind durch Integrationstests abgedeckt. |
| **K5: Kernfunktionen funktionieren ohne JavaScript** | ⚠️ | Server-seitige Form-Posts und Redirects sind getestet; der präfixierte No-JavaScript-Browserflow ist blockiert. |
| **N1: Konfiguration zur Laufzeit ohne Image-Neubau** | ⚠️ | Verschiedene `APP_BASE_PATH`-Werte wurden mit demselben Binary erfolgreich gestartet. Der Wechsel desselben Docker-Images zwischen beiden Modi ist noch zu verifizieren. |
| **N2: Standardbetrieb ist rückwärtskompatibel** | ✅ | Leerer/Default-Pfad und `/` werden zu einem leeren Präfix normalisiert; bestehende Root-URLs bleiben unverändert. |
| **N3: Keine Migration oder Änderung gespeicherter Rezeptdaten** | ✅ | Es gibt keine neue Migration und keine Änderung an Rezept- oder Saved-Filter-Datenwerten. |
| **N4: Kein mobiler horizontaler Overflow bei 390px** | ⚠️ | Header-Wrapping, layoutneutrale geschlossene Overlays und Viewport-Begrenzung offener Tooltips sind implementiert. Die entscheidende Chromium-Messung steht aus. |
| **N5: Barrierefreiheit, HTMX und bestehende 44px-Assertions bleiben erhalten** | ⚠️ | ARIA-Beschriftungen und die bestehenden Formular-/Button-Assertions bleiben erhalten; Browser- und Accessibility-Läufe sind ausstehend. |
| **N6: Reverse Proxy kann andere Pfade unabhängig routen** | ⚠️ | nginx-Beispiele für exakt `/rezepte` und `/rezepte/` ohne Strippen sind dokumentiert; der manuelle Proxy-Test steht aus. |

---

## Prüfung gegen Definition of Done

### Code-Qualität

- ✅ `cargo build` — fehlerfrei.
- ✅ `cargo check --all-targets` — keine Warnungen.
- ✅ `cargo clippy --all-targets -- -D warnings` — keine Warnungen.
- ✅ `cargo fmt --check` — korrekt formatiert.
- ✅ Statische Review zu Namen, Funktionsumfang, Duplikation und ungenutztem Code ohne offenen Code-Befund.

### Architektur-Einhaltung

- ✅ Rust + Axum + Askama + sqlx + SQLite + HTMX; SSR und normale Form-Posts bleiben erhalten.
- ✅ Deep Links mit Query-Parametern und progressive Enhancement-Struktur bleiben erhalten.
- ⚠️ No-JavaScript- und HTMX-Browserflüsse sind geschrieben, aber nicht ausführbar verifiziert.
- ✅ Keine globale `overflow-x: hidden`-Maskierung und keine HTML-Umschreibung durch den Proxy.

### Testing

- ✅ Unit- und Rust-Integrationstests für Happy Paths, Root-Kompatibilität und Konfigurationsfehler.
- ✅ Playwright-Tests für Präfix, No-JavaScript, HTMX, mobile Overlays und Viewport-Ränder geschrieben.
- ⚠️ `npm run test:e2e` konnte nicht erfolgreich ausgeführt werden; Chromium scheitert bereits beim Start an `libglib-2.0.so.0` und weiteren fehlenden Bibliotheken.
- ⚠️ Für den Browserstartfehler liegt ein Playwright `error-context.md` vor; produktive Layout-Traces können ohne startenden Browser nicht entstehen.

### Funktionale Anforderungen und Error Handling

- ⚠️ Nicht alle Akzeptanzkriterien sind aufgrund der ausstehenden Browser-/Proxy-Läufe final verifiziert.
- ✅ Query, Fragmente, leere Segmente, Axum-Capture-/Wildcard-Syntax sowie nicht literale/nicht-ASCII-Zeichen und Prozentkodierung werden validiert.
- ✅ 15 ungültige Startwerte wurden real ausgeführt: jeweils Exit 1 mit Konfigurationsfehler und ohne Panic.

### Deployment und Dokumentation

- ⚠️ Docker-Image-, ARM64- und Container-Start sind durch die blockierte Paketquelle `deb.debian.org` nicht verifiziert.
- ✅ Vorhandene SQLite-Initialisierung und Migrationen laufen in den Rust-Tests erfolgreich.
- ✅ `architecture.md`, `pi/PI.md`, `pi/Dockerfile`, `pi/deploy_to_pi.sh` und Story-Plan sind aktualisiert.

### Sicherheit und Performance

- ✅ Keine neuen Secrets, Datenbank-Queries oder N+1-Probleme; HTML-Escaping bleibt für Attribute erhalten, Inline-JavaScript verwendet zusätzlich JSON-Serialisierung.
- ✅ Gespeicherte Filter bleiben query-only; nutzerautorisierte Markdown-HTML-Inhalte werden nicht umgeschrieben.

---

## Test-Ergebnisse

| Prüfung | Ergebnis |
|---------|----------|
| `cargo test --all-targets` | ✅ 436 bestanden, 0 fehlgeschlagen, 0 ignoriert in 23 Suites |
| `cargo build` / `cargo check --all-targets` | ✅ bestanden |
| `cargo clippy --all-targets -- -D warnings` | ✅ bestanden |
| `cargo fmt --check` / `git diff --check HEAD` | ✅ bestanden |
| Capture-/Wildcard-Regressionstest | ✅ zunächst rot, nach Validierungserweiterung grün |
| URL-Encoding-Regressionstest für Leerzeichen, Nicht-ASCII, Prozentkodierung und weitere nicht literale Zeichen | ✅ zunächst rot, nach Validierungserweiterung grün; `/rezepte&archiv's` bleibt akzeptiert |
| JavaScript-Serialisierungs-Regressionstest für `/rezepte&archiv's` | ✅ zunächst rot mit `&#38;`/`&#39;` im Skript, nach `|json|safe` grün; alle 17 Basispfad-Tests bestehen |
| Realer Startup-Smoke für 15 ungültige Basispfade | ✅ jeweils Exit 1, kein Panic |
| Realer Healthcheck-Smoke für sechs akzeptierte Werte | ✅ jeweils HTTP 200 |
| Simulierter SSH-/Docker-Deployment-Lauf | ✅ zunächst rot bei `/rezepte&archiv` (`archiv: not found`), nach zentraler Quotierung grün für Root, `/rezepte`, `&`, `'`, Klammern, Semikolon und Dollarzeichen; Basispfad bleibt ein Einzelargument |
| Deployment mit `PI_DOCKER='sudo docker'` | ✅ zunächst rot mit `sudo docker: not found`, nach Argumentvektor-Verarbeitung grün; `sudo` führt nachweislich `docker load` und `docker run` aus |
| Node `--check` für sechs aktuell gerenderte Inline-Skripte mit Sonderzeichen-Basispfad | ✅ Syntax fehlerfrei und JSON-Strings ohne HTML-Entities; kein Ersatz für Browser-Layouttests |
| Playwright Root `--list` | ⚠️ 237 Tests in 31 Dateien entdeckt, nicht ausgeführt |
| Playwright Präfix `--list` | ⚠️ 5 Tests in einer Datei entdeckt, nicht ausgeführt |
| Zielgerichtete Mobile- und Präfix-Browseraufrufe | ⚠️ vor dem ersten Testschritt durch fehlende Chromium-Bibliotheken blockiert |
| Docker Build / Container / ARM64 / Reverse Proxy | ⚠️ nicht verifiziert; Netzwerkpolicy beziehungsweise Zielumgebung fehlt |

---

## Behobene Review-Befunde

1. **Axum-Capture-/Wildcard-Syntax konnte im Basispfad einen Router-Panic auslösen.** Die Validierung lehnt `{}`, `:` und `*` nun vor dem Routerbau ab; Unit-Test und reale Starttests sind grün.
2. **HTML-escapte Basispfade erzeugten fehlerhafte Inline-JavaScript-Strings.** In `<script>` werden HTML-Entities nicht dekodiert. Die drei betroffenen Stellen in `templates/index.html`, `templates/recipes/form.html` und `templates/recipes/confirm_delete.html` verwenden jetzt `|json|safe`; Askamas `serde_json`-Feature ist aktiviert. Der Regressionstest mit `/rezepte&archiv's` war zunächst rot und ist jetzt grün.
3. **Akzeptierte Leer-/Nicht-ASCII-Zeichen erzeugten nicht routbare URLs.** Browser kodieren solche Pfade prozentual, Axum matcht hier jedoch literal. Die Validierung akzeptiert jetzt nur unkodierte ASCII-Pfadzeichen und lehnt auch Prozentkodierung kontrolliert ab. Der neue Regressionstest war zunächst rot und ist jetzt grün; `&` und `'` bleiben als literale Pfadzeichen erlaubt.
4. **Die Remote-Shell interpretierte Sonderzeichen beim Deployment.** `pi/deploy_to_pi.sh` quotet jetzt alle SSH-Argumente zentral mit `printf '%q'`; der Image-Transfer und die übrigen Remote-Aufrufe wurden auf sichere Argumentvektoren umgestellt. Der Deployment-Test führt die erzeugten Befehle durch eine gefakte Remote-Shell aus und war bei `/rezepte&archiv` zunächst rot. Danach bleiben alle getesteten akzeptierten Sonderzeichen-Pfade unveränderte Einzelargumente.
5. **Die erste Quotierungsfassung behandelte `PI_DOCKER='sudo docker'` als einen Dateinamen.** Der Follow-up-Audit fand diese Regression bei der dokumentierten Konfiguration. `PI_DOCKER` wird jetzt mit `read -r -a` in einen Argumentvektor zerlegt und in der Load-Pipeline als `"$@"` weitergereicht. Der zweite Deployment-Test war mit `sudo docker: not found` zunächst rot und ist nach der Umstellung grün.

---

## Empfohlene Nacharbeit

### Prio 1 (blockiert die fachliche Endabnahme)

1. **Browser-Verifikation nachholen**
   - In einer Umgebung mit Chromium-Systembibliotheken `npm run test:e2e` ausführen.
   - Insbesondere den ursprünglichen mobilen Test 3, Test 3b und Test 4 ausführen.
   - Bestätigen: `scrollWidth <= 390` für geschlossene und geöffnete Overlays, Tooltips an beiden Viewport-Rändern vollständig sichtbar, Hamburger-Menü bedienbar und bestehende 44px-Assertions grün.
   - Bei einem weiteren Overflow Element-Bounding-Boxes analysieren; nicht mit globalem `overflow-x: hidden` überdecken.

2. **Docker- und Reverse-Proxy-Verifikation nachholen**
   - Dasselbe Image nacheinander mit `APP_BASE_PATH=` und `APP_BASE_PATH=/rezepte` starten, einschließlich Healthcheck.
   - ARM64-Build und Container-Start auf der Zielumgebung prüfen.
   - nginx so testen, dass `/rezepte` unverändert ankommt, der query-erhaltende Redirect auf `/rezepte/` funktioniert und andere Locations unverändert bleiben.

### Prio 2

- Keine offenen codebezogenen Prio-2-Befunde aus diesem Review.

---

## Fazit

**Gesamtbewertung:** ⚠️ Nacharbeit beziehungsweise Verifikation erforderlich

Die Implementierung und die statischen beziehungsweise Rust-seitigen Prüfungen sind überzeugend; die Review-Befunde zu Routensyntax, JavaScript-Serialisierung, URL-Kodierung und SSH-Deployment-Quotierung wurden mit Regressionstests behoben. Der mobile Overflow-Fix ist implementiert, aber erst nach erfolgreichen Browser-, Docker- und Reverse-Proxy-Läufen fachlich abnehmbar.

**Nächste Schritte:**

1. `npm run test:e2e` in einer browserfähigen Umgebung ausführen und den mobilen Overflow konkret messen.
2. Docker-/ARM64- und nginx-Tests in der Zielumgebung nachholen und danach den Story-Status auf abgenommen setzen.
