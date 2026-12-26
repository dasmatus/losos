---
title: Mesh CI
sidebar_position: 4.65
slug: /manual/mesh-ci
---

# Mesh CI

![Mesh CI: der Runner dieser Box und wann er Jobs anderer Boxen nimmt, dann die Läufe, einer abgebrochen, einer fehlgeschlagen und zwei bestanden, oben Workflow ausführen.](@site/docs/img/mesh-ci-de.png)

Mesh CI ist der Build-Dienst des Mesh. Es baut, was du in deine
Repositorys in [LosOS Repos](losos-repos) pushst, nach den
GitHub-Actions-Workflows im Ordner `.github/workflows/` des Commits, und die
Boxen deines Mesh teilen sich die Jobs. **Mesh CI** in der Seitenleiste
öffnet es unter `/ci`.

Mesh CI führt keine Prüfungen aus. LosOS Repos prüft jeden Push selbst,
also schreibt Mesh CI nichts an den Commit oder in die Checks eines
Pull-Requests und führt keine `pull_request`-Workflows aus.

## Wann Mesh CI da ist \{#when-mesh-ci-is-there}

Mesh CI gibt es nur, solange die Box ihren Speicher mit einem Mesh teilt,
dem sie beigetreten ist (siehe [Speichermodi](../types/storage-modes)).
Ist das Teilen aus oder die Box in keinem Mesh, gibt es kein **Mesh CI** in
der Seitenleiste, und kein Workflow läuft. Läufe, die es schon gab,
bleiben auf der Platte und werden wieder angezeigt, sobald Mesh CI wieder an
ist.

## Läufe \{#runs}

Die Seite zeigt die neuesten Läufe zuerst: den Workflow, seine Nummer, was
ihn gestartet hat (ein Push oder **Workflow ausführen**),
das Repository, den Commit und wie lange er gedauert hat. Öffne einen Lauf,
um seine Jobs zu sehen. Bei jedem Job steht, wo er lief: **Diese Box**
oder **Mesh** mit dem Namen der Box, die ihn übernommen hat. Wähle einen
Job, um sein Log Schritt für Schritt zu lesen, mit dem Exit-Code jedes
Schritts und den Ausgaben des Jobs.

**Lauf abbrechen** stoppt die Jobs eines Laufs, und ihre Container werden
entfernt. **Erneut ausführen** startet dieselben Workflows auf demselben
Commit.

**Workflow ausführen** startet einen Workflow, der `workflow_dispatch`
unter seinen Auslösern hat. Gib das Repository als `besitzer/name` an,
einen Branch (den Standard-Branch, wenn du das Feld leer lässt), drücke
**Workflows suchen** und wähle einen aus.

[Dein eigener Editor](../reference/code-editors.md#in-your-own-editor) kann
vorschlagen, was in einen Workflow passt, und markieren, was Mesh CI nicht
ausführt.

![Ein bestandener Lauf: seine vier Jobs, jeder mit der Box im Mesh, auf der er lief, und die Schritte eines Jobs mit Ausgabe und Dauer.](@site/docs/img/mesh-ci-run-de.png)

## Wo ein Job läuft \{#where-a-job-runs}

Ein Job geht ins Mesh, wo jede Box, die ihren Runner verleiht, ihn
übernehmen kann, außer wenn:

- sein `runs-on` `self-hosted` nennt;
- sein Repository privat ist, außer `losos.ci.privateOnMesh` ist an. Eine
  andere Box würde den Code sehen;
- die Box keine Edge in Reichweite hat.

Dann läuft er auf dieser Box. Ein Job, dessen `runs-on` `losos-desktop`
nennt, geht stattdessen an einen Firmenrechner: siehe [Firmenrechner](#company-computers).

## Firmenrechner \{#company-computers}

Ein LosOS-Desktop-Rechner, der mit dieser Box verbunden ist (siehe
[LosOS-Desktop-Rechner](../types/company-edge.md#losos-desktop-computers)),
nimmt die Jobs, deren `runs-on` `losos-desktop` und den Namen des Rechners
nennt. So ein Job wartet auf dieser Box, bis der Rechner nach ihm fragt, was
er alle paar Sekunden tut, solange er im Firmennetz ist, und geht nie ins
Mesh.

Ein Firmenrechner führt keine Shell und keine anderen Actions aus. Seine
Schritte sind nur diese, jeweils mit dem gezeigten `with:`:

| Schritt | `with:` | Was der Rechner tut |
|---|---|---|
| `losos/desktop-status` | | Nennt seine Version, seinen Update-Kanal und die Firmenkonten |
| `losos/desktop-update` | | Aktualisiert sich sofort |
| `losos/desktop-reboot` | | Startet eine Minute nach dem Job neu |
| `losos/desktop-channel` | `channel` | Wechselt zu einem anderen Update-Kanal |
| `losos/desktop-lock` | `user` | Sperrt ein Firmenkonto |
| `losos/desktop-unlock` | `user` | Entsperrt ein Firmenkonto |

Alles andere (`run:`, eine andere Action, ein Container, `env:`) lässt den
Job scheitern, bevor er den Rechner erreicht, und der Rechner prüft die
Liste vor jedem Schritt noch einmal. `${{ }}`-Ausdrücke in `with:` werden
auf dieser Box ausgewertet. Eine Matrix erreicht mehrere Rechner:

```yaml
on: workflow_dispatch
jobs:
  update:
    strategy:
      matrix:
        computer: [reception, laptop-7]
    runs-on: [losos-desktop, '${{ matrix.computer }}']
    steps:
      - uses: losos/desktop-update
      - uses: losos/desktop-reboot
```

Ein Job, nach dem sein Rechner einen Tag lang nicht gefragt hat oder dessen
Rechner zwei Minuten lang nichts meldet, endet mit einem Fehler.

## Den Runner dieser Box verleihen \{#lending-this-boxs-runner}

**Jobs anderer Boxen ausführen** unter **Runner dieser Box** legt fest,
wann diese Box Jobs vom Rest des Mesh übernimmt:

- **Immer**;
- **Im Rechenfenster**, zu den Stunden, die auf der Seite Mesh eingestellt
  sind (Standard);
- **Nie**. Die Box führt ihre eigenen Jobs weiter aus.

Die Box nimmt einen Job nach dem anderen. Ein Job läuft unter dem Konto
`shared` in einem Container ohne Root, ohne Zugang zum eigenen Netz der Box
oder zu irgendetwas anderem im LAN. Er bekommt höchstens
`losos.ci.runner.memory` Speicher (standardmäßig 2 GB) und
`losos.ci.runner.cpus` Rechenzeit (1,5 Kerne), mit niedriger Priorität,
damit die eigene Arbeit der Box vorgeht.

## Was ein Workflow nutzen kann \{#what-a-workflow-can-use}

Workflows werden als GitHub-Actions-Workflows gelesen, also laufen die
meisten unverändert:

- `on: push` und `workflow_dispatch`, mit Branch- und Tag-Filtern. Ein
  `pull_request`-Trigger startet nichts;
- Jobs mit `needs`, `if`, `strategy.matrix`, `outputs`, `env`, `defaults`
  und `timeout-minutes` sowie die `${{ }}`-Ausdrücke;
- Schritte mit `run` und Actions aus `uses`: JavaScript-, Composite- und
  Docker-Actions von GitHub, Actions im Repository (`./pfad`) und
  `docker://`-Images;
- `container` und `services`. Ein Service ist unter seinem Namen und auf
  `localhost` erreichbar, und sein Health-Check besteht, bevor die
  Schritte beginnen.

Ein Job ohne `container` läuft im eigenen Image von LosOS: bash, die
üblichen Kommandozeilen-Werkzeuge, git und curl. `losos.ci.runner.images`
ordnet `runs-on`-Labels andere Images zu, etwa
`ubuntu-latest=docker.io/library/ubuntu:24.04`.

Manche Teile von GitHub Actions brauchen GitHubs eigene Dienste, und das
Log sagt es, wo sie vorkommen:

- `actions/checkout` tut nichts: die Dateien des Commits liegen schon im
  Arbeitsordner;
- `actions/cache` behält nichts;
- `secrets` ist leer, `schedule` löst nie aus, und wiederverwendbare
  Workflows (`jobs.<id>.uses`) werden abgelehnt.

## Artefakte \{#artifacts}

`actions/upload-artifact` behält Dateien beim Lauf, und
`actions/download-artifact` gibt sie einem späteren Job desselben Laufs,
mit `name` und `path` wie auf GitHub. Die Dateien landen immer auf der
Box, die den Lauf gestartet hat, auch wenn eine andere Box des Mesh sie
gebaut hat: die Edge hält sie nur, bis diese Box sie abgeholt hat. Die
Seite des Laufs listet sie, jede als `.tar.gz` zum Herunterladen. Ein
Artefakt darf bis zu 24 MiB groß sein, ein Job kann 16 behalten, und sie werden
mit dem Lauf gelöscht.

## Mit Nix bauen \{#building-with-nix}

Das eigene Image von LosOS enthält Nix mit eingeschalteten Flakes, also
kann ein Schritt selbst `nix build` ausführen. Der Schritt
`losos/nix-build` tut das und behält das Ergebnis als Artefakt des
Laufs:

```yaml
- uses: losos/nix-build@v1
  id: site
  with:
    flake: .#site       # Standard ist .#default
    name: site          # das Artefakt; Standard ist nix-build
- run: ls "${{ steps.site.outputs.path }}"
```

Ein Ordner kommt als seine Dateien zurück. Ein Ergebnis, das eine Datei
ist, etwa ein Image aus `dockerTools`, behält seinen Namen, also ist das
Artefakt eines Images bereit für `podman load`. Für das, was Nix gebaut
hat, gelten die Grenzen eines Artefakts.

## Container und pm \{#containers-and-pm}

Die Box startet und stoppt die Container jedes Jobs mit dem Paketmanager
[pm](https://github.com/losos-project/pm), über das eigene pm-Plugin von
Mesh CI. Das Plugin ist signiert, und pm lädt kein Plugin, das es nicht
ist. Es ist nur für die Container von Mesh CI zuständig, deren Namen mit
`lci-` beginnen, und führt nichts als root aus.

Ein Schritt kann auch ein pm-Rezept mit der Action `losos-project/pm`
bauen:

```yaml
- uses: losos-project/pm@v0
  id: pkg
  with:
    recipe: pkg/build.rhai
    trust: 3f0c…   # der öffentliche Schlüssel in Hex, mit dem das Rezept signiert ist
- run: ls -l ${{ steps.pkg.outputs.archive }}
```

pm baut das Rezept in seiner eigenen Sandbox, im Arbeitsordner des Jobs, und
die Ausgabe `archive` ist das Paket, das es gebaut hat. Das Rezept muss mit
einem Schlüssel aus `trust` signiert sein. `command: explain` sagt, was das
Rezept tun würde, ohne es zu bauen, und `permissive: true` gibt pm
`--permissive` mit.

## Einstellungen \{#settings}

Im Bereich **Erweitert**:

- `losos.ci.enable` schaltet Mesh CI aus;
- `losos.ci.privateOnMesh` lässt die Jobs privater Repositorys auf
  anderen Boxen laufen;
- `losos.ci.runner.memory`, `losos.ci.runner.cpus` und
  `losos.ci.runner.images` sind oben beschrieben.
