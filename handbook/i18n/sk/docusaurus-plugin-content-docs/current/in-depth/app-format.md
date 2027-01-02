---
title: Formát aplikácií
sidebar_position: 4.8
mdx:
  format: md
---

# Formát aplikácií

![Obchod: vaše aplikácie, aplikácie na boxe a stránky pod položkou Obchod v bočnom paneli.](@site/docs/img/apps-sk.png)

Aplikácia pre zariadenie LosOS je jeden súbor Compose a súbory vedľa neho.
Zariadenie ju spúšťa ako stack na vlastnom [Dockeri](docker.md) účtu
`notshared`, jedna služba Swarmu na každú službu v súbore, a nepotrebuje na to
žiadne ďalšie zariadenie. Ten istý formát sa používa pre aplikácie z dvoch
zdrojov:

- aplikácie, ktoré zariadeniu pošle vlastník alebo program, ktorý pre neho
  pracuje,
- vlastné aplikácie zariadenia, deklarované v Nixe cez `losos.apps.builtin`.

Zariadenie už neinštaluje Helm charty. Chart, ktorý nainštalovalo staršie
zariadenie, beží ďalej, kým ho neodstránite.

[Váš vlastný editor](../reference/code-editors.md#in-your-own-editor) vie pri
písaní súboru navrhovať kľúče, ktoré sú nižšie.

## Súbor

```yaml
x-losos:
  port: 8080            # port, na ktorom počúva stránka aplikácie
services:
  web:
    image: docker.io/library/nginx:1.27-alpine
    command: ["nginx", "-g", "daemon off;", "-c", "/site/nginx.conf"]
    volumes:
      - ./site:/site:ro       # priečinok, ktorý aplikácia prináša
      - data:/var/lib/board   # dáta aplikácie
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

`x-losos` je blok samotného zariadenia:

| Kľúč | Význam |
|---|---|
| `port` | Port, na ktorom počúva stránka aplikácie. Tam vedie odkaz **Otvoriť** aj presmerovanie z LAN. Bez neho zariadenie vyberie port uvedený v `ports` alebo `expose`, prednostne službu s názvom `web` alebo `ui`. |
| `images` | Archívy obrazov v úložisku Nix, načítané pred spustením aplikácie. Pre aplikácie zostavené Nixom; aplikácia odinakiaľ si obrazy stiahne z registra. |

## Čo s ním zariadenie urobí

Každá služba beží:

- na vlastnej sieti zariadenia (`network_mode: host`), takže `ports` a
  `expose` zariadeniu iba určujú, kde aplikácia počúva;
- ako uid 1000 v kontajneri a mimo neho ako jedno z podriadených id
  používateľa `docker-notshared`, nikdy ako samotný `notshared`. Priečinok
  s dátami aplikácie môže `notshared` otvoriť a čítať v ňom každý súbor, ktorý
  si aplikácia nenechá pre seba;
- bez oprávnení (capabilities) a s `no-new-privileges`;
- znova sa spustí, ak ju nik nezastavil, pokiaľ súbor nehovorí inak;
- so štítkami (labels) tak, ako sú napísané, okrem tých pod `traefik.` alebo
  `losos.`, ktoré sa zahodia.

Traefik na zariadení otvorí aplikáciu na jej porte v lokálnej sieti podľa
súboru s cestou, ktorý zapíše zariadenie, a pustí dnu iba lokálnu sieť.

Služby na seba nečakajú: Swarm ich spustí všetky naraz a tú, ktorá skončí,
spustí znova, takže `depends_on` nemá žiadny účinok. `restart: "no"` je pre
službu, ktorá raz prebehne a skončí.

Služby sa navzájom nájdu menom: každý názov služby sa preloží na `127.0.0.1`.
Keďže zdieľajú jednu sieť, musia počúvať na rôznych portoch, všetkých od 1024
vyššie, a na žiadnom z portov, ktoré si zariadenie necháva pre seba (jeho
webový server, administrátorské API na 8082, LosOS Repos na 3000, PostgreSQL
na 5432, Redis na 6379, porty klastra, rozsah presmerovaní 30000 až 30099).

Zväzky:

| V súbore | Na zariadení |
|---|---|
| `name:/path`, s `name` pod `volumes:` | `/home/notshared/data/apps/<app>/<name>`, zostáva aj po odstránení aplikácie |
| `./path:/path` | súbor alebo priečinok, ktorý aplikácia prináša, iba na čítanie |
| samotné `/path` | anonymný zväzok v úložisku Dockeru, vymaže sa s kontajnerom |
| `type: tmpfs` | pamäť |

Keď úložisko zdieľajú aspoň tri zariadenia, všetky pomenované zväzky aplikácie
sú [uložené na troch z nich](docker-volumes.md#apps) a v súbore na to netreba
nič písať. `driver: losos` je povolený a nič nemení. Veľkosť a počet kópií
vyberá zariadenie.

Zo `secrets:` a `configs:` so súborom `file:`, ktorý aplikácia prináša, sa
stanú tajomstvá (secrets) a konfigurácie (configs) Swarmu. Služba ich číta na
`/run/secrets/<name>` a `/<name>`. Tajomstvo je zašifrované vo vlastnom
úložisku Swarmu a nikdy nie je uložené na disku ako súbor kontajnera. Môže mať
500 KB, konfigurácia 1000 KB a ani jedno nesmie byť prázdne. `env_file` musí
pomenovať súbor, ktorý aplikácia prináša.

Zariadenie odmietne, vetou, ktorá pomenuje službu a kľúč: `privileged`,
`cap_add`, `devices`, `pid` alebo `ipc`, akýkoľvek `network_mode` okrem
`host`, `build` (aplikácie sa na zariadení nezostavujú), `extends`,
`volumes_from`, `sysctls`, cestu mimo aplikácie (`/etc`, `../`), pomenovaný
zväzok s iným ovládačom než `losos` alebo `local`, s `driver_opts` alebo
označený ako `external`, port pod 1024 alebo port, ktorý si zariadenie
necháva, a port, ktorý používa iná aplikácia.

Ešte predtým zariadenie prečíta každý kľúč a hodnotu súboru, v akejkoľvek
hĺbke, a odmietne ten, ktorý pomenúva niečo, čo dáva prístup ku kontajnerovému
enginu: socket Dockeru, Podmanu alebo containerd (`docker.sock`,
`/run/podman`, `/run/containerd`), porty démona 2375 a 2376, alebo
`DOCKER_HOST`, `CONTAINER_HOST` či `PODMAN_HOST`. Kontajner, ktorý sa k nemu
dostane, môže spustiť ďalší s pripojeným celým zariadením, preto to nesmie
žiadna aplikácia, ani v štítku či príkaze.

Odmietne aj text, ktorý by sa dal prečítať ako viac než jeho vlastná hodnota v
zoznamoch, z ktorých zariadenie stack číta: zalomenie riadka alebo iný
riadiaci znak kdekoľvek okrem slova v `command`, slova v `entrypoint` za prvým
a hodnoty v `environment`, `image`, ktorý nie je odkazom na obraz, `platform`,
ktorá nie je `os/arch`, a `depends_on`, ktorý nepomenúva službu aplikácie.
Skript na viac riadkov v `command` je v poriadku.

## Kontroly stavu a aktualizácie

Služba s kľúčom `healthcheck` sa počíta za spustenú, až keď jej kontrola
prejde. Bez neho sa použije kontrola z obrazu, a ak ju nemá ani ten, stačí,
že kontajner beží. Aplikácia je `running`, keď bežia všetky jej služby a na
jej porte niečo odpovedá.

Nová verzia aplikácie vymení iba služby, ktoré sa zmenili. Tajomstvá,
konfigurácie a priložené súbory sú pomenované podľa obsahu, takže zmenené
heslo vymení aj služby, ktoré ho čítajú, a žiadne iné.

| Služba | Ako sa vymení |
|---|---|
| nemá port a neukladá dáta | Najprv sa spustí nová kópia a stará sa zastaví, až keď nová funguje. |
| počúva na porte alebo ukladá dáta | Najprv sa zastaví stará kópia. Na sieti zariadenia nemôžu obe počúvať na jednom porte a nesmú zapisovať do jedného priečinka. |

Ak sa nová verzia nespustí alebo jej kontrola neprejde, zariadenie sa samo
vráti k predchádzajúcej verzii vrátane súborov, tajomstiev a nastavení.
Aplikácia je potom `failed` s týmto dôvodom a stará verzia beží ďalej.

Aktualizácia použije obraz, ktorý už zariadenie má. S `pull_policy: always` ho
najprv stiahne znova, pre značku ako `latest`, ktorá neskôr označuje novší
obraz. Návrat vždy spustí obraz, ktorý bežal predtým, aj keď jeho značka už
označuje iný.

## Inštalácia

Súbor aj súbory vedľa neho pošlite na [API zariadenia](../reference/api.md)
mutáciou `appInstallCompose`. Prvý blok je dopyt, druhý sú jeho
`variables`:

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

`release` pomenuje aplikáciu a jej priečinok s dátami: malé písmeno, potom
najviac 39 malých písmen, číslic alebo pomlčiek. Súbory sú text, najviac
500 a spolu 4 MiB. Odpoveďou je záznam aplikácie s `phase: "installing"`;
dopyt `appsList` ju ukáže ako `running` alebo `failed`, s dôvodom. Poslanie
toho istého názvu znova aplikáciu nahradí a zachová jej dáta aj port.

Aplikácia dostane port z `losos.apps.ports`, dostupný iba z lokálnej siete.
**Odstrániť** na paneli **Obchod** alebo mutácia `appRemove` ju
zastaví a port zatvorí. Priečinok s dátami zostane.

## Vlastné aplikácie zariadenia

Modul prináša jednu z aplikácií zariadenia takto:

```nix
losos.apps.builtin.board = {
  compose = {
    "x-losos" = {
      port = 8091;
      images = [ boardImage ]; # obraz z pkgs.dockerTools
    };
    services.web = {
      image = "localhost/board:1";
      volumes = [ "data:/var/lib/board" ];
    };
    volumes.data = { };
  };
  files = ./board-files; # alebo null
  path = "/board/";
};
```

Pri každom štarte ju `losos-builtin-board.service` pripraví ako nainštalovanú
aplikáciu a spustí. S `path` ju nginx zariadenia poskytuje na tejto ceste, bez
predpony a iba do lokálnej siete, ak nie je `lanOnly = false`;
`locationConfig` pridá do tej location riadky nginx. Jej názov si
nainštalovaná aplikácia nemôže vziať a panel **Obchod** ju nemôže odstrániť.

:::caution[Kto posiela požiadavku]
Aplikácia na sieti hostiteľa počúva na porte, ku ktorému sa dostane každý
proces na zariadení, aj ostatné aplikácie. Hlavičku, ktorú nastaví nginx,
napríklad kto je prihlásený, nesmie brať ako dôkaz. Služba, ktorá to
potrebuje, beží na sokete Unix, ktorý môže otvoriť iba nginx, mimo tohto
formátu.
:::

## Kde je to uložené

| Čo | Kde |
|---|---|
| Záznam aplikácie a súbory, ako prišli | `/var/lib/losos/apps/<app>/` (iba root) |
| Repozitár aplikácií: súbor Compose a súbory každej aplikácie, jeden commit na inštaláciu, aktualizáciu a odstránenie | `/var/lib/losos-podman/notshared/apps/<app>/` (vlastný Git repozitár používateľa `notshared`) |
| Stack, ktorý práve beží, kópia roota | `/var/lib/losos-stacks/held/app-<app>/current/stack.json` |
| Súbory, ktoré jej služby pripájajú, jeden priečinok na verziu | `/var/lib/losos-stacks/notshared/<app>/` |
| Obrazy, tajomstvá a konfigurácie | `/var/lib/losos-docker/notshared` |
| Dáta aplikácie | `/home/notshared/data/apps/<app>/` |
| Jednotka, ktorá ju spúšťa | `losos-docker-notshared.service`: Docker svoje stacky spustí znova sám |
| Záznam poslednej inštalácie | `/var/lib/losos/apps/<app>/job.log` |

Aplikácia zo zariadenia, ktoré ešte spúšťalo aplikácie na Podmane, sa pri
prvom štarte novej verzie raz presunie aj s dátami a portom.

Pravidlá sú v `backend/apps-core/src/compose/`, jednotky v `modules/apps/` a
`losos-stack` v `modules/stacks.nix` posiela stack Dockeru a kontroluje, či
beží. `nix/tests/apps.nix` spustí zariadenie a na ňom jednu aplikáciu každého
druhu, `nix/tests/apps-update.nix` jednu aktualizuje, jednu pokazí a zmení
heslo.

Repozitár aplikácií je oddelený od konfigurácie zariadenia v `/etc/nixos` a
patrí používateľovi `notshared`, takže história toho, čo vlastník spúšťal, je
v jeho účte a nie v konfigurácii zariadenia. Chart je v ňom uložený ako súbor
Compose, ktorý z neho zariadenie urobilo. Vlastné aplikácie zariadenia v ňom
nie sú: patria do konfigurácie. Súbory aplikácie môžu obsahovať jej heslá,
preto repozitár nemôže čítať nikto okrem `notshared` (a roota).
