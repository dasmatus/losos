---
title: App-Format
sidebar_position: 4.8
mdx:
  format: md
---

# App-Format

![Der Store: deine Apps, die Apps auf der Box und die Seiten unter Store in der Seitenleiste.](@site/docs/img/apps-de.png)

Eine App für eine LosOS-Box ist eine Compose-Datei und die Dateien daneben.
Die Box führt sie als Stack auf dem eigenen [Docker](docker.md) von
`notshared` aus, ein Swarm-Dienst pro Dienst der Datei, und braucht dafür
keine andere Box. Dasselbe Format gilt für Apps aus zwei Quellen:

- Apps, die ein Besitzer oder ein Programm in seinem Auftrag an die Box
  schickt,
- die eigenen Apps der Box, in Nix mit `losos.apps.builtin` deklariert.

Die Box installiert keine Helm-Charts mehr. Ein Chart, das eine ältere Box
installiert hat, läuft weiter, bis du es entfernst.

[Dein eigener Editor](../reference/code-editors.md#in-your-own-editor) kann die
Schlüssel unten vorschlagen, während du die Datei schreibst.

## Die Datei

```yaml
x-losos:
  port: 8080            # der Port, auf dem die Seite der App lauscht
services:
  web:
    image: docker.io/library/nginx:1.27-alpine
    command: ["nginx", "-g", "daemon off;", "-c", "/site/nginx.conf"]
    volumes:
      - ./site:/site:ro       # ein Ordner, den die App mitbringt
      - data:/var/lib/board   # die Daten der App
  db:
    image: docker.io/library/postgres:17
    environment:
      PGPORT: "5433"
    volumes:
      - db:/var/lib/postgresql/data
volumes:
  data: {}
  db: {}
```

`x-losos` ist der eigene Block der Box:

| Schlüssel | Bedeutung |
|---|---|
| `port` | Der Port, auf dem die Seite der App lauscht. Der Link **Öffnen** und die Weiterleitung im LAN gehen dorthin. Ohne ihn wählt die Box einen Port aus `ports` oder `expose` und bevorzugt einen Dienst namens `web` oder `ui`. |
| `images` | Image-Archive im Nix-Store, geladen bevor die App startet. Für Apps, die mit Nix gebaut sind; eine App von anderswo holt ihre Images aus einer Registry. |

## Was die Box damit macht

Jeder Dienst läuft:

- im eigenen Netz der Box (`network_mode: host`), daher geben `ports` und
  `expose` nur an, wo die App lauscht;
- als uid 1000 im Container und außerhalb als eine der Sub-IDs von
  `docker-notshared`, nie als `notshared` selbst. `notshared` kann den
  Datenordner der App öffnen und jede Datei lesen, die die App nicht für sich
  behält;
- ohne Capabilities und mit `no-new-privileges`;
- neu gestartet, solange ihn niemand angehalten hat, wenn die Datei nichts
  anderes sagt;
- mit seinen Labels, wie sie geschrieben sind, außer denen unter `traefik.`
  oder `losos.`, die entfernt werden.

Traefik auf der Box öffnet die App auf ihrem Port im lokalen Netz nach einer
Routendatei, die die Box schreibt, und lässt nur das lokale Netz herein.

Dienste warten nicht aufeinander: Swarm startet alle zugleich und startet
einen neu, wenn er endet, deshalb hat `depends_on` keine Wirkung.
`restart: "no"` ist für einen Dienst, der einmal läuft und dann endet.

Dienste finden einander über ihren Namen: Jeder Dienstname wird zu `127.0.0.1`
aufgelöst. Weil sie ein Netz teilen, müssen sie auf verschiedenen Ports
lauschen, alle ab 1024, und auf keinem der Ports, die die Box für sich behält
(ihr Webserver, ihre Admin-API auf 8082, LosOS Repos auf 3000, PostgreSQL auf
5432, Redis auf 6379, die Ports des Clusters, der Weiterleitungsbereich 30000
bis 30099).

Volumes:

| In der Datei | Auf der Box |
|---|---|
| `name:/path`, mit `name` unter `volumes:` | `/home/notshared/data/apps/<app>/<name>`, bleibt, wenn die App entfernt wird |
| `./path:/path` | eine Datei oder ein Ordner, den die App mitbringt, schreibgeschützt |
| `/path` allein | ein anonymes Volume im Speicher von Docker, wird mit dem Container gelöscht |
| `type: tmpfs` | Arbeitsspeicher |

Teilen mindestens drei Boxen ihren Speicher, liegen alle benannten Volumes
einer App [auf dreien davon](docker-volumes.md#apps), ohne dass in der Datei
etwas dafür steht. `driver: losos` ist erlaubt und ändert nichts. Größe und
Zahl der Kopien wählt die Box.

Aus `secrets:` und `configs:` mit einer `file:`, die die App mitbringt,
werden Secrets und Configs von Swarm. Ein Dienst liest sie unter
`/run/secrets/<name>` und `/<name>`. Ein Secret liegt verschlüsselt im
eigenen Speicher von Swarm und nie als Datei des Containers auf der Platte.
Es darf 500 KB groß sein, eine Config 1000 KB, und beide dürfen nicht leer
sein. `env_file` muss eine Datei nennen, die die App mitbringt.

Die Box lehnt ab, mit einem Satz, der den Dienst und den Schlüssel nennt:
`privileged`, `cap_add`, `devices`, `pid` oder `ipc`, jeden `network_mode`
außer `host`, `build` (Apps werden nicht auf der Box gebaut), `extends`,
`volumes_from`, `sysctls`, einen Pfad außerhalb der App (`/etc`, `../`),
ein benanntes Volume mit einem anderen Treiber als `losos` oder `local`, mit
`driver_opts` oder mit `external`, einen Port unter 1024 oder einen, den die
Box behält, und einen Port, den eine andere App nutzt.

Davor liest die Box jeden Schlüssel und Wert der Datei, in jeder Tiefe, und
lehnt einen ab, der etwas nennt, das Zugang zu einer Container-Engine gibt:
einen Socket von Docker, Podman oder containerd (`docker.sock`, `/run/podman`,
`/run/containerd`), die Daemon-Ports 2375 und 2376, oder `DOCKER_HOST`,
`CONTAINER_HOST` oder `PODMAN_HOST`. Ein Container, der eine erreicht, kann
einen weiteren mit der ganzen Box eingehängt starten, also darf das keine App,
auch nicht in einem Label oder einem Befehl.

Sie lehnt auch Text ab, der sich als mehr als sein eigener Wert in den Listen
lesen ließe, aus denen die Box einen Stack liest: einen Zeilenumbruch oder ein
anderes Steuerzeichen außer in einem Wort von `command`, einem Wort von
`entrypoint` nach dem ersten und einem Wert von `environment`, ein `image`,
das kein Image-Verweis ist, eine `platform`, die nicht `os/arch` ist, und ein
`depends_on`, das keinen Dienst der App nennt. Ein Skript über mehrere Zeilen
in `command` ist in Ordnung.

## Zustandsprüfungen und Updates

Ein Dienst mit `healthcheck` gilt erst als laufend, wenn seine Prüfung
besteht. Ohne sie gilt die Prüfung des Images, und wenn auch das keine hat,
muss der Container nur laufen. Die App ist `running`, wenn alle ihre Dienste
laufen und auf ihrem Port etwas antwortet.

Eine neue Version einer App ersetzt nur die Dienste, die sich geändert haben.
Secrets, Configs und mitgebrachte Dateien heißen nach ihrem Inhalt, also
ersetzt ein geändertes Passwort auch die Dienste, die es lesen, und keine
anderen.

| Der Dienst | Wie er ersetzt wird |
|---|---|
| hat keinen Port und speichert keine Daten | Die neue Kopie startet zuerst, die alte hält an, sobald die neue funktioniert. |
| lauscht auf einem Port oder speichert Daten | Die alte Kopie hält zuerst an. Im Netz der Box können beide nicht denselben Port belegen, und sie dürfen nicht in denselben Ordner schreiben. |

Startet die neue Version nicht oder besteht ihre Prüfung nicht, kehrt die Box
von selbst zur vorherigen Version zurück, samt Dateien, Secrets und
Einstellungen. Die App ist dann `failed` mit diesem Grund, und die alte
Version läuft weiter.

Eine Aktualisierung nutzt das Image, das die Box schon hat. Mit
`pull_policy: always` wird es zuerst neu geholt, für ein Tag wie `latest`, das
später ein neueres Image bezeichnet. Die Rückkehr startet immer das Image, das
vorher lief, auch wenn sein Tag inzwischen ein anderes bezeichnet.

## Eine installieren

Schicke die Datei und die Dateien daneben mit der Mutation `appInstallCompose` an
[die API der Box](../reference/api.md). Der erste Block ist die Abfrage, der
zweite sind ihre `variables`:

```graphql
mutation Install($input: ComposeAppInput!) {
  appInstallCompose(input: $input) { release phase }
}
```

```json
{
  "input": {
    "release": "board",
    "title": "Board",
    "compose": "x-losos:\n  port: 8080\nservices: ...",
    "files": { "site/nginx.conf": "...", "site/index.html": "..." }
  }
}
```

`release` benennt die App und ihren Datenordner: ein Kleinbuchstabe, dann
bis zu 39 Kleinbuchstaben, Ziffern oder Bindestriche. Die Dateien sind
Text, höchstens 500 und zusammen 4 MiB. Die Antwort ist der Eintrag der App
mit `phase: "installing"`; die Abfrage `appsList` zeigt sie danach als `running`
oder `failed`, mit dem Grund. Derselbe Name noch einmal ersetzt die App und
behält ihre Daten und ihren Port.

Die App bekommt einen Port aus `losos.apps.ports`, nur aus dem lokalen Netz
erreichbar. **Entfernen** im Bereich **Store** oder die Mutation `appRemove`
hält sie an und schließt den Port. Der Datenordner bleibt.

## Die eigenen Apps der Box

Ein Modul bringt eine der Apps der Box so mit:

```nix
losos.apps.builtin.board = {
  compose = {
    "x-losos" = {
      port = 8091;
      images = [ boardImage ]; # ein Image aus pkgs.dockerTools
    };
    services.web = {
      image = "localhost/board:1";
      volumes = [ "data:/var/lib/board" ];
    };
    volumes.data = { };
  };
  files = ./board-files; # oder null
  path = "/board/";
};
```

Bei jedem Start bereitet `losos-builtin-board.service` sie vor wie eine
installierte App und startet sie. Mit `path` liefert das nginx der Box sie
dort aus, ohne das Präfix und nur ins lokale Netz, außer mit
`lanOnly = false`; `locationConfig` fügt dieser Location nginx-Zeilen hinzu.
Ihren Namen kann keine installierte App bekommen, und der Bereich **Store**
kann sie nicht entfernen.

:::caution[Wer eine Anfrage sendet]
Eine App im Netz des Hosts lauscht auf einem Port, den jeder Prozess auf
der Box erreicht, auch die anderen Apps. Sie darf einen Header, den nginx
setzt, etwa wer angemeldet ist, nicht als Beweis nehmen. Ein Dienst, der
das braucht, läuft auf einem Unix-Socket, den nur nginx öffnen kann,
außerhalb dieses Formats.
:::

## Wo es gespeichert ist

| Was | Wo |
|---|---|
| Der Eintrag der App und die Dateien, wie sie kamen | `/var/lib/losos/apps/<app>/` (nur root) |
| Das App-Repository: Compose-Datei und Dateien jeder App, ein Commit pro Installation, Aktualisierung und Entfernung | `/var/lib/losos-podman/notshared/apps/<app>/` (ein eigenes Git-Repository von `notshared`) |
| Der Stack, der jetzt läuft, die Kopie von root | `/var/lib/losos-stacks/held/app-<app>/current/stack.json` |
| Die Dateien, die ihre Dienste einbinden, ein Ordner pro Version | `/var/lib/losos-stacks/notshared/<app>/` |
| Images, Secrets und Configs | `/var/lib/losos-docker/notshared` |
| Die Daten der App | `/home/notshared/data/apps/<app>/` |
| Die Unit, die sie ausführt | `losos-docker-notshared.service`: Docker startet seine Stacks von selbst wieder |
| Das Protokoll der letzten Installation | `/var/lib/losos/apps/<app>/job.log` |

Eine App von einer Box, die Apps noch auf Podman ausgeführt hat, wird beim
ersten Start der neuen Version einmal verschoben, samt Daten und Port.

Die Regeln stehen in `backend/apps-core/src/compose/`, die Units in `modules/apps/`,
und `losos-stack` in `modules/stacks.nix` schickt einen Stack an Docker und
prüft, ob er läuft. `nix/tests/apps.nix` startet eine Box und führt darauf
eine App jeder Art aus, `nix/tests/apps-update.nix` aktualisiert eine, macht
eine kaputt und ändert ein Passwort.

Das App-Repository ist von der Konfiguration der Box in `/etc/nixos` getrennt
und gehört `notshared`, damit die Geschichte dessen, was der Besitzer
ausgeführt hat, in seinem Konto liegt und nicht in der Konfiguration der Box.
Ein Chart liegt dort als die Compose-Datei, die die Box daraus gemacht hat.
Die eigenen Apps der Box sind nicht darin: Sie gehören zur Konfiguration. Die
Dateien einer App können ihre Passwörter enthalten, deshalb kann niemand außer
`notshared` (und root) das Repository lesen.
