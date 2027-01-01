---
title: Eine Anmeldeadresse für alle Boxen
sidebar_position: 6.6
mdx:
  format: md
---

# Eine Anmeldeadresse für alle Boxen

Eine Edge, die mehrere Boxen bedient, kann eine einzige Adresse haben, bei der
alle anfangen. Du gibst dort deinen Namen ein, und die Edge leitet dich zu
einer Box weiter, die dein Konto hat. Das Passwort gibst du erst auf der Seite
der Box ein, also erreicht kein Passwort die Edge.

Die LosOS-App benutzt dieselbe Adresse. Findet sie eine Edge, die eine hat,
zeigt sie statt der Boxen dieser Edge eine einzige Frage, **Ich bin** und
deinen Namen. Boxen, die zu keiner solchen Edge gehören, zeigt die App weiter
an.

## Einschalten

Setze auf der Edge `losos.edgeGateway.signIn.enable`. Ein
[Edge-Gateway-Rechner](edge-federation.md) hat es schon an. Auf den Boxen ist
nichts einzustellen: Sie nennen der Edge ihre Konten, sobald sie danach fragt.

Die Adresse ist `/sign-in` unter der Adresse der Edge im lokalen Netz, zum
Beispiel `http://<edge>.local:8443/sign-in`, und unter den Namen in
`losos.edgeGateway.landing.hosts`. Im lokalen Netz führt sie zum
`.local`-Namen der Box. Aus dem Internet führt sie zu LosOS Cloud unter dem
öffentlichen Namen der Box, weil die Admin-Seiten aus dem Internet gesperrt
sind.

Bedient die Edge auch Boxen anderer Leute, liste die zusammengehörenden in
`losos.edgeGateway.signIn.boxes` auf.

## Auf welche Box du kommst

- Hat eine Box dein Konto, kommst du auf diese Box.
- Haben es mehrere, kommst du jedes Mal auf dieselbe. Solange diese stark
  ausgelastet ist, kommst du auf die am wenigsten ausgelastete der anderen.
- Eine Box, die nicht mehr antwortet, wird ausgelassen, also kommst du auf
  eine andere, die dein Konto hat.
- `anna@den` führt `anna` zur Box mit dem Namen `den`.
- Auch ein Name, den keine Box hat, führt zu einer Box. So verrät die Seite
  nicht, welche Namen es gibt.

Die Boxen kopieren ihre Konten nicht untereinander. Wer sein Konto nur auf
einer Box hat, kann sich nicht anmelden, solange diese aus ist. Wer auf der
[Seite „Personen“ des Edge-Gateways](./edge-web-ui.md#people) hinzugefügt wurde,
hat ein Konto auf jeder Box, die ihm beigetreten ist.

## Was die Edge erfährt

Jede Box schickt ihre Konten mit dem Heartbeat, jeden Namen als HMAC-SHA256
mit dem Tunnel-Token der Box als Schlüssel. Ausgeschaltete Konten lässt sie
weg. Wer den Verkehr mitliest, erfährt keine Namen. Die Edge kennt das Token,
also kann, wer die Edge betreibt, prüfen, ob ein erratener Name ein Konto hat.
Die Edge sieht auch den Namen, den jemand auf der Seite eingibt.

Schalte das nur für Boxen ein, die zu einem Haushalt oder einer Firma gehören.
Jede von ihnen kann behaupten, ein Konto zu haben, und wer diesen Namen
eingibt, kann zu ihr geleitet und dort nach dem Passwort gefragt werden.
