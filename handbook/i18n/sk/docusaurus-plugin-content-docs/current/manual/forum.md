---
title: LosOS Fórum a blogy
sidebar_position: 4.75
slug: /manual/forum
---

# LosOS Fórum a blogy

LosOS Fórum je vlastné miesto zariadenia na rozhovory: kategórie s témami a
odpoveďami na veci, ktoré sa oplatí ponechať, a kanály na rýchle správy.
Každý, kto má na zariadení účet, má aj blog, ktorý môžu sledovať ľudia
inde vo fedivesmíre (Mastodon a iné servery ActivityPub). Oboje nájdete na
`https://<adresa>/forum/` a `https://<adresa>/blog/`, v bočnom paneli pod
**Fórum** a **Blogy**.

![LosOS Fórum v pohľade kategórií so sekciami General, Announcements, Lounge a Blog comments a prepínačom na vytvorenie novej kategórie.](@site/docs/img/forum.png)

## Kto môže čítať a kto písať

Fórum a blogy si môže prečítať ktokoľvek, kto sa k zariadeniu dostane, aj
bez účtu, takže ich nájdu aj vyhľadávače. Stránky kreslí zariadenie a
fungujú rovnako aj s vypnutým JavaScriptom.

Ak chcete písať, prihláste sa cez LosOS Login. Písanie je otvorené, kým sa
zariadenie dostane priamo k oficiálnemu edge alebo je súčasťou hlavného
klastra. Za miestnou bránou alebo úplne bez edge zostanú stránky čitateľné
a povedia, prečo sa nedá nič uverejniť; formuláre sa vrátia, keď sa vráti
spojenie.

## Kategórie a témy

Úvodná stránka ukazuje kategórie s ich najnovšou témou. **Najnovšie**
ukazuje najnovšie témy zo všetkých kategórií. Otvorte kategóriu a novú tému
začnite cez **Nová téma**; odpovede patria na koniec témy. Príspevky sú v
Markdowne.

Svoje príspevky môžete zmeniť alebo odstrániť. Správcovia môžu tému aj
pripnúť navrch kategórie, zamknúť ju pred odpoveďami, odstrániť akýkoľvek
príspevok a pridávať kategórie. Témy v kategórii **Announcements** začínajú iba správcovia.

## Kanály

Kanál, napríklad **Lounge**, je jeden priebežný rozhovor. Napíšte správu a
stlačte Enter; Shift+Enter začne nový riadok. Nové správy sa objavia samy
každých pár sekúnd. S vypnutým JavaScriptom formulár odošle správu aj tak a
stránka ukáže nové správy, keď sa znovu načíta.

## Váš blog

Váš blog je na `/blog/<vaše meno>`. Príspevok uverejníte cez **Napísať článok**;
text je MDX, rovnako ako v LosOS Office a Poznámkach, a adresu zariadenie
odvodí z názvu. Príspevok môžete neskôr zmeniť alebo stiahnuť.

Každý príspevok má pod sebou komentáre. Sú to témy v kategórii **Blog comments** vo Fóre, takže odpoveď tam a komentár pod príspevkom sú to isté.

## Vo fedivesmíre

Kým je písanie otvorené a zariadenie má verejný názov (vašu vlastnú doménu
alebo názov, ktorý mu dá jeho edge), každý blog je aj účtom vo fedivesmíre,
`@<vaše meno>@<verejný názov>`. Vyhľadajte ho z Mastodonu a sledujte ako
ktorýkoľvek iný účet. Nové príspevky, zmeny a odstránenia idú sledujúcim;
ich odpovede na príspevok prídu ako komentáre pod ním a odpoveď, ktorú jej
autor zmaže, zmizne aj tu.

Každá požiadavka medzi servermi je podpísaná. Zariadenie prijme aktivitu,
iba keď jej podpis sedí ku kľúču účtu uvedeného ako odosielateľ, a nikdy
nesťahuje adresy vo vašej vlastnej sieti v mene niekoho iného.

## Iné aplikácie

Iné aplikácie na zariadení čítajú Fórum a píšu doň cez GraphQL. Pošlite
`POST` na `/api/forum/graphql` s hlavičkou `Content-Type: application/json` a
text v GraphQL vložte do tela ako `query`: `{"query": "..."}`. Takto prečítate
prvých 30 komentárov pod príspevkom na blogu:

```graphql
query {
  comments(ref: "blog:ana/hello") { posts { author body } }
}
```

Na čítanie netreba účet. Pri písaní musí požiadavka niesť cookie relácie LosOS
Login danej osoby; token v hlavičke `Authorization` tu nefunguje. Takto pridáte
komentár ako prihlásená osoba:

```graphql
mutation {
  comment(input: {
    ref: "blog:ana/hello"
    title: "Hello"
    url: "/blog/ana/hello"
    body: "Nice post."
  }) {
    post { id }
  }
}
```

Prvý komentár k `ref` otvorí tému v kategórii **Blog comments**; ďalšie na ňu
odpovedajú.

Aj odmietnutá požiadavka môže mať stav HTTP 200, preto hľadajte `errors`.
`extensions.status` je 401, keď nikto nie je prihlásený, a 409, kým je písanie
zatvorené. Formát opisuje [API zariadenia](../reference/api.md#errors).

## Zálohy

Fórum, blogy, ich sledujúci a podpisové kľúče blogov sú jeden súbor,
`/var/lib/losos-forum/forum.sqlite`, ktorý záloha zariadenia skopíruje a
obnova vráti späť.

Súbor spravuje databázový stroj Turso. Zariadenie, ktoré ho predtým viedlo
v SQLite, pri prvom spustení prenesie každú tému, príspevok aj sledujúceho
a starší súbor nechá vedľa ako `forum.sqlite.before-turso`. Nič ho nemaže.
