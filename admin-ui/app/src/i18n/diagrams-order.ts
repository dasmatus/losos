import { defineMessages } from "./define";

/* Ordering the hardware a diagram draws. */
export default defineMessages({
  "dg.order.button": { en: "Order", sk: "Objednať", de: "Bestellen" },
  "dg.order.title": { en: "Order this setup", sk: "Objednať túto zostavu", de: "Diesen Aufbau bestellen" },
  "dg.order.counted": {
    en: "The canvas has {boxes} and {gateways}, so the order starts there. Change the numbers before you pay.",
    sk: "Na ploche je {boxes} a {gateways}, objednávka začína odtiaľ. Pred platbou môžete počty zmeniť.",
    de: "Auf der Arbeitsfläche stehen {boxes} und {gateways}, die Bestellung beginnt damit. Du kannst die Mengen vor dem Bezahlen ändern.",
  },
  "dg.order.boxes": {
    en: { one: "{count} box", other: "{count} boxes" },
    sk: { one: "{count} zariadenie", few: "{count} zariadenia", many: "{count} zariadenia", other: "{count} zariadení" },
    de: { one: "{count} Box", other: "{count} Boxen" },
  },
  "dg.order.gateways": {
    en: { one: "{count} edge gateway", other: "{count} edge gateways" },
    sk: { one: "{count} edge brána", few: "{count} edge brány", many: "{count} edge brány", other: "{count} edge brán" },
    de: { one: "{count} Edge-Gateway", other: "{count} Edge-Gateways" },
  },
  "dg.order.fewer": { en: "Fewer: {name}", sk: "Menej: {name}", de: "Weniger: {name}" },
  "dg.order.more": { en: "More: {name}", sk: "Viac: {name}", de: "Mehr: {name}" },
  "dg.order.quantity": { en: "Quantity of {name}", sk: "Počet: {name}", de: "Menge: {name}" },
  "dg.order.total": { en: "Total", sk: "Spolu", de: "Summe" },
  "dg.order.cancel": { en: "Cancel", sk: "Zrušiť", de: "Abbrechen" },
  "dg.order.next": { en: "Continue", sk: "Pokračovať", de: "Weiter" },
  "dg.order.back": { en: "Back", sk: "Späť", de: "Zurück" },
  "dg.order.shipTitle": { en: "Where it ships", sk: "Kam sa doručí", de: "Wohin geliefert wird" },
  "dg.order.name": { en: "Name", sk: "Meno", de: "Name" },
  "dg.order.street": { en: "Street and number", sk: "Ulica a číslo", de: "Straße und Hausnummer" },
  "dg.order.city": { en: "City", sk: "Mesto", de: "Ort" },
  "dg.order.postal": { en: "Postal code", sk: "PSČ", de: "Postleitzahl" },
  "dg.order.country": { en: "Country", sk: "Krajina", de: "Land" },
  "dg.order.from": { en: "Pays from", sk: "Platí sa z", de: "Bezahlt wird von" },
  "dg.order.fromBox": { en: "This box's wallet, {address}", sk: "Peňaženka tohto zariadenia, {address}", de: "Wallet dieser Box, {address}" },
  "dg.order.fromBrowser": { en: "Browser wallet, {address}", sk: "Peňaženka v prehliadači, {address}", de: "Browser-Wallet, {address}" },
  "dg.order.password": { en: "Wallet password", sk: "Heslo peňaženky", de: "Wallet-Passwort" },
  "dg.order.noWallet": {
    en: "Hardware is paid in USDC. Set up a wallet on the Market pane first.",
    sk: "Hardvér sa platí v USDC. Najprv si nastavte peňaženku na paneli Trh.",
    de: "Hardware wird in USDC bezahlt. Richte zuerst im Bereich Markt eine Wallet ein.",
  },
  "dg.order.openMarket": { en: "Open the Market pane", sk: "Otvoriť panel Trh", de: "Bereich Markt öffnen" },
  "dg.order.pay": { en: "Pay {amount} in USDC", sk: "Zaplatiť {amount} v USDC", de: "{amount} in USDC bezahlen" },
  "dg.order.paying": { en: "Paying", sk: "Platí sa", de: "Wird bezahlt" },
  "dg.order.paid": {
    en: "Paid. The order ships to {name}, {city}.",
    sk: "Zaplatené. Objednávka sa doručí: {name}, {city}.",
    de: "Bezahlt. Die Bestellung geht an {name}, {city}.",
  },
  "dg.order.done": { en: "Done", sk: "Hotovo", de: "Fertig" },
  "dg.order.noOfficialEdge": {
    en: "Ordering goes through an official edge, and this box has none in reach right now.",
    sk: "Objednávka ide cez oficiálny edge a toto zariadenie teraz žiadny nedosiahne.",
    de: "Bestellungen laufen über eine offizielle Edge, und diese Box erreicht gerade keine.",
  },
  "dg.order.notSold": {
    en: "The official edge this box uses does not sell hardware.",
    sk: "Oficiálny edge, ktorý toto zariadenie používa, nepredáva hardvér.",
    de: "Die offizielle Edge dieser Box verkauft keine Hardware.",
  },
  "dg.order.failed": {
    en: "The order did not go through: {detail}",
    sk: "Objednávka neprešla: {detail}",
    de: "Die Bestellung ging nicht durch: {detail}",
  },
});
