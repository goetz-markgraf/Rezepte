# Story 48: Konfigurierbarer Basispfad

**Epic:** Epic 7: Technische Grundlagen
**Status:** Implementiert – Browser- und Docker-Verifikation ausstehend

---

## 1. Story-Satz

Als **Betreiber der Anwendung** möchte ich **die Rezepte-Anwendung unter einem eigenen URL-Pfad wie `/rezepte` betreiben**, damit **ich sie auf demselben Server neben anderen Anwendungen bereitstellen kann**.

---

## 2. Weiterer Kontext

Auf dem Zielserver sollen mehrere Webanwendungen über denselben Hostnamen erreichbar sein. Die Rezepte-Anwendung wird deshalb nicht mehr zwingend direkt unter `/`, sondern beispielsweise unter `/rezepte` eingebunden. Der Zugriff erfolgt weiterhin ausschließlich im LAN und ohne Anmeldung.

Ohne konfigurierten Basispfad soll sich für die Nutzerinnen und Nutzer nichts ändern. Mit konfiguriertem Basispfad müssen sämtliche Seiten, Deep Links und Interaktionen innerhalb dieses Pfades bleiben, damit keine Anfragen versehentlich bei einer anderen Anwendung landen.

---

## 3. Akzeptanzkriterien

### Funktionale Kriterien

```gherkin
Angenommen es ist kein Basispfad konfiguriert
Wenn die Nutzerin die Anwendung öffnet
Dann bleibt die Rezeptliste wie bisher unter `/` erreichbar
Und alle bestehenden Funktionen funktionieren unverändert

Angenommen der Basispfad `/rezepte` ist konfiguriert
Wenn die Nutzerin `/rezepte/` öffnet
Dann sieht sie die Rezeptliste
Und Stylesheets, Skripte und Bilder werden ebenfalls unter `/rezepte/` geladen

Angenommen der Basispfad `/rezepte` ist konfiguriert
Wenn die Nutzerin navigiert, sucht, filtert oder ein Rezept erstellt, bearbeitet und löscht
Dann bleiben alle Seitenaufrufe, Formularaktionen, HTMX-Aufrufe und Weiterleitungen unter `/rezepte`
Und die jeweilige Funktion verhält sich wie beim Betrieb ohne Basispfad

Angenommen der Basispfad `/rezepte` ist konfiguriert
Wenn die Nutzerin ein Lesezeichen für eine Rezept-Detailseite oder eine gefilterte Liste öffnet
Dann ist die Seite einschließlich ihrer Query-Parameter direkt unter `/rezepte` erreichbar

Angenommen der Basispfad `/rezepte` ist konfiguriert
Wenn die Nutzerin die Kernfunktionen ohne JavaScript verwendet
Dann funktionieren Navigation sowie Erstellen, Bearbeiten und Löschen weiterhin vollständig
```

### Nicht-funktionale Kriterien

- Der Basispfad ist bei jedem Anwendungsstart konfigurierbar; ein Neubauen des Docker-Images ist nicht erforderlich.
- Der Standardbetrieb unter `/` bleibt rückwärtskompatibel.
- Es sind keine Datenbankmigrationen oder Änderungen an gespeicherten Rezeptdaten erforderlich.
- Die Anwendung unterstützt weiterhin aktuelle Desktop- und Mobile-Browser; auf einem 390px breiten Mobile-Viewport darf weder das Formular noch der Header horizontal überlaufen. Geschlossene Tooltips und Menüs dürfen die Layoutbreite nicht vergrößern, geöffnete Tooltips bleiben bedienbar.
- Die bestehende Barrierefreiheit und die progressive Verbesserung mit HTMX bleiben erhalten; die bestehenden Assertions für mobiles Formularfeld und Speichern-Button (mindestens 44px) bleiben ebenfalls erhalten.
- Der Reverse Proxy oder Ingress kann andere Pfade unabhängig davon an andere Anwendungen weiterleiten.

### Teststrategie

- Rust-Integrationstests prüfen den Betrieb mit und ohne Basispfad einschließlich Assets und Redirects. Unit- und Starttests decken ungültige Basispfade ab; ein Regressionstest stellt sicher, dass Inline-JavaScript auch akzeptierte Basispfade mit HTML-/JavaScript-Sonderzeichen wie `&` und `'` korrekt als JSON serialisiert.
- Playwright prüft einen vollständigen Nutzerflow unter `/rezepte`, damit auch gerenderte Links und Browser-Navigation abgedeckt sind.
- Die vorhandene Testsuite muss im Standardbetrieb weiterhin erfolgreich sein; ein deterministischer Mobile-Test seedet geplante Rezepte und prüft an beiden Viewport-Rändern geschlossene sowie geöffnete Tooltips bei 390px.
- Die Browser-Ausführung und die mobile Overflow-Prüfung sind in der aktuellen Sandbox noch ausstehend, weil Chromium dort fehlende Systembibliotheken meldet.

### Abhängigkeiten & Rahmenbedingungen

- Keine Abhängigkeit zu anderen Stories.
- Die Weiterleitung des äußeren URL-Pfads an die Anwendung bleibt Aufgabe des Reverse Proxy beziehungsweise Ingress.
