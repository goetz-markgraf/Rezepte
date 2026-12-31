# Raspberry-Pi-Deployment für die Rezepte-App

Dieses Verzeichnis enthält ausschließlich das Deployment der Rezepte-App. Der Reverse Proxy wird separat außerhalb dieses Repositories verwaltet.

## Aufbau

- Das Image wird auf dem Mac mit Docker Buildx für `linux/arm64` gebaut.
- `deploy_to_pi.sh` überträgt es mit `docker save`, `gzip` und SSH auf den Pi; eine Registry ist nicht nötig.
- Dieses Deployment startet auf dem Pi nur den App-Container `rezepte` mit `--restart unless-stopped`.
- Die App verwendet auf dem Pi das Host-Netzwerk und lauscht ausschließlich auf `127.0.0.1:8080`. Port 8080 ist damit nicht aus dem LAN erreichbar.
- Die vorhandene SQLite-Datenbank wird nicht kopiert. Der alte Pfad wird als Bind-Mount verwendet:

  ```text
  /home/<PI_USER>/rezepte/data:/data
  ```

  Damit liegt die Datei im Container unter `/data/recipes.db` und auf dem Pi weiterhin unter `/home/<PI_USER>/rezepte/data/recipes.db`.

## Voraussetzungen

Auf dem Mac werden Docker Desktop mit Buildx, `ssh`, `scp` und `gzip` benötigt. Auf dem Pi wird für dieses Deployment Docker Engine benötigt; Rust und ein lokal installiertes nginx nicht. Der extern verwaltete Reverse Proxy und seine Voraussetzungen sind nicht Bestandteil dieser Anleitung.

Der SSH-Zugang muss funktionieren. Standardmäßig verwendet das Skript:

```text
PI_SSH_TARGET=<lokales USER>@markgrafen-pi
PI_APP_DIR=/home/<PI_USER>/rezepte
PI_DATA_DIR=/home/<PI_USER>/rezepte/data
```

Wenn der SSH-Alias in `~/.ssh/config` bereits Benutzer und Hostname enthält, kann der Alias direkt verwendet werden:

```bash
PI_SSH_TARGET=markgrafen-pi PI_USER=pi pi/update_pi.sh
```

Der Docker-Benutzer auf dem Pi muss Docker ohne zusätzliche Passwortabfrage verwenden dürfen, beispielsweise über die Gruppe `docker`. Alternativ kann `PI_DOCKER='sudo docker'` gesetzt werden, sofern `sudo` über SSH nicht interaktiv nach einem Passwort fragt. Der Wert wird an Leerzeichen in ein Kommando und seine Argumente zerlegt, beispielsweise auch `PI_DOCKER='sudo -n docker'`.

## Erstes Deployment

Vor der Umstellung ein Backup der vorhandenen Datenbank erstellen:

```bash
pi/backup_db.sh
```

Danach auf dem Mac im Projektverzeichnis:

```bash
pi/build.sh
pi/deploy_to_pi.sh
```

`build.sh` erzeugt das ARM64-Image lokal. `pi/deploy_to_pi.sh` überträgt genau dieses Image und startet den App-Container. Der Reverse Proxy ist nicht Teil dieses Deployments.

## Updates

Für ein Update reicht auf dem Mac:

```bash
pi/update_pi.sh
```

Das Skript führt Build und Deployment der App nacheinander aus. Ein vorhandener App-Container wird ersetzt; das Datenverzeichnis und die Datenbank bleiben unangetastet.

Die einzelnen App-Schritte sind auch getrennt möglich:

```bash
pi/build.sh
pi/deploy_to_pi.sh
```

Der Transfer entspricht im Kern diesem Kommando:

```bash
docker save rezepte:latest | gzip | ssh <PI_SSH_TARGET> 'gunzip | docker load'
```

## Netzwerk-Zugriff über den externen Reverse Proxy

Der Reverse Proxy wird separat außerhalb dieses Repositories verwaltet. Die App und der extern verwaltete nginx-Container verwenden auf dem Pi das Host-Netzwerk (`--network host` beziehungsweise `network_mode: host`). Dadurch bezeichnet `127.0.0.1` in beiden Containern dieselbe Loopback-Schnittstelle des Pi:

- Die App lauscht nur auf `127.0.0.1:8080` und ist nicht mehr direkt über `http://<IP-des-Pi>:8080` erreichbar.
- Der extern verwaltete nginx-Container lauscht auf Port 80 und leitet die für Rezepte bestimmten HTTP-Requests an `http://127.0.0.1:8080` weiter.
- Der Zugriff aus dem LAN erfolgt standardmäßig über `http://<IP-des-Pi>/`, mit Basispfad entsprechend über `http://<IP-des-Pi>/rezepte/`.

Das Host-Netzwerk wird für das App-Deployment auf dem Linux-basierten Raspberry Pi verwendet, nicht auf dem Mac.

Bei gesetztem `APP_BASE_PATH` ist die App unter diesem Präfix erreichbar, beispielsweise unter `/rezepte`; `/rezepte` leitet query-erhaltend auf `/rezepte/` weiter. Der Reverse Proxy muss den Pfad unverändert an die App weiterreichen und das Präfix nicht entfernen. Für nginx genügt dafür beispielsweise:

```nginx
location = /rezepte {
    proxy_pass http://127.0.0.1:8080;
}

location /rezepte/ {
    proxy_pass http://127.0.0.1:8080;
}
```

Die exakte Location leitet auch das nackte `/rezepte` an die App weiter, damit deren query-erhaltender Redirect auf `/rezepte/` funktionieren kann. Wichtig ist der fehlende trailing slash an `proxy_pass`. Die App erzeugt Links, Assets, Formulare, HTMX-Attribute und Redirects selbst mit dem Präfix; `sub_filter` und `proxy_redirect` sind dafür nicht erforderlich.

## Konfiguration

Die Skripte lesen diese optionalen Umgebungsvariablen:

| Variable | Standard | Bedeutung |
|----------|----------|-----------|
| `IMAGE_NAME` | `rezepte:latest` | Name des lokalen und entfernten Images |
| `APP_BASE_PATH` | `/rezepte` bei `update_pi.sh`, sonst leer | Optionaler URL-Basis-Pfad, beispielsweise `/rezepte` |
| `BUILD_PLATFORM` | `linux/arm64` | Zielplattform für `build.sh` |
| `PI_HOST` | `markgrafen-pi` | SSH-Hostname des Pi |
| `PI_USER` | `$USER` | Benutzer für SSH und den Standard-Pfad |
| `PI_SSH_TARGET` | `$PI_USER@$PI_HOST` | Vollständiges SSH-Ziel |
| `PI_APP_DIR` | `/home/$PI_USER/rezepte` | Bisheriges App-Verzeichnis auf dem Pi |
| `PI_DATA_DIR` | `$PI_APP_DIR/data` | Zu mountendes Datenverzeichnis |
| `CONTAINER_NAME` | `rezepte` | Name des App-Containers |
| `PI_DOCKER` | `docker` | Docker-Kommando und optionale Argumente auf dem Pi, durch Leerzeichen getrennt |
| `BACKUP_DIR` | `./backup` | Ziel für `backup_db.sh` |

Der Basis-Pfad kann ohne Image-Neubau beim Deployment gesetzt werden:

```bash
APP_BASE_PATH=/rezepte pi/deploy_to_pi.sh
```

`update_pi.sh` verwendet `/rezepte`, wenn `APP_BASE_PATH` nicht gesetzt ist. Ein ausdrücklich leerer Wert behält den Root-Betrieb bei:

```bash
APP_BASE_PATH= pi/update_pi.sh
```

Ein individuell gesetzter Wert wird unverändert übernommen. Der direkte Aufruf von `deploy_to_pi.sh` ohne `APP_BASE_PATH` verwendet weiterhin den leeren Standard. Der Basispfad muss aus unkodierten ASCII-Pfadzeichen bestehen; Leerzeichen, Nicht-ASCII-Zeichen, Prozentkodierung, Query/Fragment, leere Segmente und Axum-Routensyntax werden beim Start abgelehnt.

Auf einem Mac mit Apple Silicon läuft der ARM64-Build nativ. Auf einem Intel-Mac verwendet Docker Emulation; der Build kann dann deutlich länger dauern.
