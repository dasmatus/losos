---
title: API zariadenia
sidebar_position: 1.5
slug: /reference/api
---

# API zariadenia

Skript môže čítať a meniť to, čo ukazujú admin stránky. Zariadenie má na to
jednu adresu, `/api/graphql`, a používa [GraphQL](https://graphql.org/learn/):
vymenujete hodnoty, ktoré chcete, a práve tie dostanete ako JSON. Tak ako admin
stránky odpovedá iba v lokálnej sieti.

## Prihlásenie \{#sign-in}

Token posielajte v hlavičke `Authorization`. Fungujú dva druhy:

- **Vaše vlastné prihlásenie.** Raz sa prihláste cez `losos login`
  ([Terminálový klient](../manual/terminal.md)). `losos auth token` potom vypíše
  token, ktorý platí najviac hodinu. Skript smie to isté, čo vy na admin
  stránkach.
- **Náhradný správcovský kľúč.** Nevyprší a môže na zariadení zmeniť čokoľvek,
  preto ho nedávajte do skriptov, ktoré môže čítať niekto iný.

Token z panela Prístupové tokeny tu nefunguje. Zariadenie ho prijme iba vo
volaní podpísanom kľúčom GPG, ku ktorému token patrí.

Príklady používajú certifikát zariadenia, aby `curl` mohol overiť, že je
pripojený k vášmu zariadeniu. Raz ho stiahnite a skontrolujte jeho odtlačok
podľa stránky [Varovanie o
certifikáte](../troubleshooting/certificate-warning.md). Namiesto
`mattbox.local` napíšte adresu, ktorú ste zadali príkazu `losos login`.

```sh
BOX=https://mattbox.local
curl -o losos-ca.crt http://mattbox.local/setup/losos-ca.crt
TOKEN=$(losos auth token)
```

## Čítanie \{#read-something}

Číta sa dopytom (query). Tento sa pýta na režim úložiska a na zaplnenie disku:

```sh
curl -sG "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  --data-urlencode 'query={ boxState { mode } storage { usedBytes totalBytes } }'
```

```json
{
  "data": {
    "boxState": { "mode": "local" },
    "storage": { "usedBytes": 48318382080, "totalBytes": 394927149056 }
  }
}
```

Dopyt môžete poslať cez `GET`, ako tu, alebo cez `POST` ako v ďalšej časti.
`GET` nikdy nič nezmení: mutáciu poslanú týmto spôsobom zariadenie odmietne.

## Zmena \{#change-something}

Mení sa mutáciou. Posiela sa cez `POST` s telom vo formáte JSON a hodnoty idú do
`variables`. Táto spustí [úlohu](../manual/jobs.md) na boxe vášho Docker Swarmu,
čo smie iba správca. Najprv zistite, aké boxy máte:

```sh
curl -sG "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  --data-urlencode 'query={ jobs { boxes { node name ready } } }'
```

Potom vložte `node` jedného z nich do súboru `job.json`:

```json
{
  "query": "mutation Run($input: JobStartInput!) { jobStart(input: $input) { id state } }",
  "variables": {
    "input": {
      "node": "node z predošlej odpovede",
      "image": "docker.io/library/alpine:3",
      "command": ["echo", "hello"],
      "vcpu": 1,
      "memoryMib": 128,
      "maxSeconds": 60
    }
  }
}
```

```sh
curl -s "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  -H 'Content-Type: application/json' \
  --data @job.json
```

V odpovedi je `id` úlohy. `jobLogs(id: "…")` prečíta jej stav a to, čo vypísala.

Viac mutácií v jednej požiadavke prebehne po sebe, v poradí, v akom ste ich
napísali. Keď jedna zlyhá, zariadenie spustí aj tie za ňou. Ak druhá závisí od
prvej, pošlite ich zvlášť.

## Chyby \{#errors}

Pole, ktoré zlyhá, v `data` chýba a je uvedené v `errors`. Ostatné polia
odpovedia. `message` hovorí prečo, `path` pomenuje pole a `extensions.status`
je číslo s významom stavového kódu HTTP:

```json
{
  "data": { "boxState": { "mode": "local" } },
  "errors": [
    {
      "message": "…",
      "path": ["jobs"],
      "extensions": { "status": 403 }
    }
  ]
}
```

| `extensions.status` | Čo znamená |
| --- | --- |
| 400 | Zariadenie neprijalo niektorú hodnotu |
| 403 | Toto nesmiete |
| 404 | Nič také neexistuje |
| 409 | Pri súčasnom nastavení zariadenia sa to nedá |
| 502, 503 | Neodpovedalo niečo, čo pole potrebuje |

Chyba v samotnom dopyte, napríklad preklep v názve poľa, `extensions.status`
nemá.

Odpoveď má stav HTTP 200, aj keď niektoré pole zlyhalo, preto musí skript hľadať
`errors`. Iný stav HTTP dostanete, keď zariadenie požiadavku vôbec nespustí:

| Stav HTTP | Prečo |
| --- | --- |
| 400 | Telo ani parametre v adrese nie sú požiadavkou GraphQL |
| 401 | Token chýba, je nesprávny alebo vypršal |
| 403 | Nie ste v lokálnej sieti |
| 405 | Mutácia prišla cez `GET` |
| 413 | Telo má viac než približne 28 MiB |
| 415 | `POST` nebol poslaný ako `application/json` |
| 429 | Priveľa nesprávnych tokenov. `Retry-After` hovorí, koľko sekúnd počkať |

Jedna požiadavka môže mať na najvyššej úrovni najviac 32 polí, spolu najviac
4 000 a najviac 16 vnorených úrovní. Väčšiu rozdeľte.

## Čo všetko ponúka \{#see-what-there-is}

Zariadenie svoje API samo opíše. Takto vypíšete všetko, čo sa dá čítať:

```sh
curl -sG "$BOX/api/graphql" --cacert losos-ca.crt \
  -H "Authorization: Bearer $TOKEN" \
  --data-urlencode 'query={ __schema { queryType { fields { name description } } } }'
```

S `mutationType` namiesto `queryType` dostanete to, čo sa dá meniť. Na hodnoty
jedného typu sa spýtajte jeho menom:

```graphql
{ __type(name: "Job") { fields { name description type { name kind ofType { name } } } } }
```

Pri vstupnom type, napríklad `JobStartInput`, napíšte `inputFields` namiesto
`fields`.

Program na GraphQL, napríklad Insomnia alebo Altair, si celý opis načíta sám.
Zadajte mu adresu a hlavičku `Authorization` a bude vám pri písaní dopĺňať názvy
polí.

Opis platí pre verziu, ktorá na zariadení beží. Aktualizácia môže polia pridať
alebo zmeniť.

## Čo v ňom nie je \{#what-is-not-in-it}

Súbory a obrázky majú vlastné adresy, rovnako aj priebežné správy o zmenách
a [záznamy](../manual/logs.md). Súbory, kalendáre, kontakty a fotky v LosOS
Cloud majú vlastnú adresu GraphQL, `/cloud/api/graphql`. Token uvedený vyššie
tam neplatí. Prihláste sa svojím menom z LosOS Login a heslom aplikácie:
`curl -u 'meno:heslo-aplikácie'`.
LosOS Cloud odpovedá cez WebDAV a CalDAV a LosOS Repos cez Git. Pozrite si
[Adresy a porty](addresses-and-ports.md).

LosOS Forum a blogy majú vlastnú adresu GraphQL: pozrite si
[Iné aplikácie](../manual/forum.md#iné-aplikácie).
