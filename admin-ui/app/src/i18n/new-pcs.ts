import { defineMessages } from "./define";

/* The edge gateway's New PCs page (src/manage/new-pcs.tsx): the switch, the
 * boxes that offer an image, and the PCs that booted from the network. */

export default defineMessages({
  "newPcs.title": { en: "New PCs", sk: "Nové počítače", de: "Neue PCs" },
  "newPcs.summary": {
    en: "Plug a PC into this network and start it from the network to install LosOS on it.",
    sk: "Zapojte počítač do tejto siete a spustite ho zo siete. LosOS sa naň nainštaluje.",
    de: "Schließe einen PC an dieses Netzwerk an und starte ihn aus dem Netzwerk, um LosOS darauf zu installieren.",
  },
  "newPcs.switch": {
    en: "Install LosOS on new PCs",
    sk: "Inštalovať LosOS na nové počítače",
    de: "LosOS auf neuen PCs installieren",
  },
  "newPcs.switchHint": {
    en: "A PC with empty disks installs by itself. A PC whose disks hold data waits here until you accept it. Anyone who can plug into this network gets the image and your boxes' settings, so turn this on only on a network you trust.",
    sk: "Počítač s prázdnymi diskami sa nainštaluje sám. Počítač, ktorý má na diskoch údaje, tu čaká, kým ho prijmete. Obraz a nastavenia vašich zariadení dostane každý, kto sa pripojí do tejto siete, preto to zapnite len v sieti, ktorej veríte.",
    de: "Ein PC mit leeren Festplatten installiert sich selbst. Ein PC, dessen Festplatten Daten enthalten, wartet hier, bis du ihn annimmst. Jeder, der sich an dieses Netzwerk anschließen kann, bekommt das Image und die Einstellungen deiner Boxen. Schalte das also nur in einem Netzwerk ein, dem du vertraust.",
  },
  "newPcs.off": {
    en: "This edge gateway does not install PCs. Turn on losos.edgeGateway.netboot.enable on it.",
    sk: "Tento edge gateway neinštaluje počítače. Zapnite na ňom losos.edgeGateway.netboot.enable.",
    de: "Dieses Edge-Gateway installiert keine PCs. Schalte darauf losos.edgeGateway.netboot.enable ein.",
  },
  "newPcs.failed": { en: "That did not work", sk: "Nepodarilo sa to", de: "Das hat nicht geklappt" },

  "newPcs.boxes": { en: "Boxes with an image", sk: "Zariadenia s obrazom", de: "Boxen mit einem Image" },
  "newPcs.boxes.none": {
    en: "No box has answered yet",
    sk: "Zatiaľ sa neozvalo žiadne zariadenie",
    de: "Noch keine Box hat geantwortet",
  },
  "newPcs.boxes.noneHint": {
    en: "A box answers when it shares with this network's edge gateways. That switch is on its Mesh page.",
    sk: "Zariadenie sa ozve, keď zdieľa s edge gateway v tejto sieti. Tento prepínač je na jeho stránke Mesh.",
    de: "Eine Box antwortet, wenn sie mit den Edge-Gateways dieses Netzwerks teilt. Den Schalter findest du auf ihrer Mesh-Seite.",
  },
  "newPcs.box.ready": { en: "Image ready", sk: "Obraz je pripravený", de: "Image bereit" },
  "newPcs.box.preparing": { en: "Preparing the image", sk: "Pripravuje obraz", de: "Bereitet das Image vor" },

  "newPcs.pcs": { en: "PCs", sk: "Počítače", de: "PCs" },
  "newPcs.pcs.none": {
    en: "No PC has started from the network yet",
    sk: "Zo siete sa zatiaľ nespustil žiadny počítač",
    de: "Noch kein PC hat aus dem Netzwerk gestartet",
  },
  "newPcs.pcs.noneHint": {
    en: "In the PC's firmware settings, turn on network boot and turn off Secure Boot.",
    sk: "V nastaveniach firmvéru počítača zapnite spúšťanie zo siete a vypnite Secure Boot.",
    de: "Schalte in den Firmware-Einstellungen des PCs den Netzwerkstart ein und Secure Boot aus.",
  },
  "newPcs.pc.unnamed": { en: "A PC", sk: "Počítač", de: "Ein PC" },
  "newPcs.pc.starting": { en: "Starting the installer", sk: "Spúšťa inštalátor", de: "Startet das Installationsprogramm" },
  "newPcs.pc.used": {
    en: "Its disks hold data. It waits for you.",
    sk: "Na diskoch má údaje. Čaká na vás.",
    de: "Seine Festplatten enthalten Daten. Er wartet auf dich.",
  },
  "newPcs.pc.accepted": {
    en: "Accepted. It installs the next time it starts from the network.",
    sk: "Prijatý. Nainštaluje sa, keď sa najbližšie spustí zo siete.",
    de: "Angenommen. Er installiert sich beim nächsten Start aus dem Netzwerk.",
  },
  "newPcs.pc.done": {
    en: "Installing with the settings of {name}",
    sk: "Inštaluje sa s nastaveniami zariadenia {name}",
    de: "Wird mit den Einstellungen von {name} installiert",
  },
  "newPcs.pc.declined": {
    en: "Declined. It starts from its own disk.",
    sk: "Odmietnutý. Spúšťa sa z vlastného disku.",
    de: "Abgelehnt. Er startet von seiner eigenen Festplatte.",
  },
  "newPcs.accept": { en: "Accept", sk: "Prijať", de: "Annehmen" },
  "newPcs.decline": { en: "Decline", sk: "Odmietnuť", de: "Ablehnen" },
  "newPcs.forget": { en: "Forget", sk: "Zabudnúť", de: "Vergessen" },
  "newPcs.forgetHint": {
    en: "Take it off the list. It is new again the next time it starts from the network.",
    sk: "Odstráni ho zo zoznamu. Keď sa najbližšie spustí zo siete, bude znova nový.",
    de: "Nimmt ihn von der Liste. Beim nächsten Start aus dem Netzwerk ist er wieder neu.",
  },

  "newPcs.erase.title": {
    en: "Erase {name} and install LosOS?",
    sk: "Vymazať {name} a nainštalovať LosOS?",
    de: "{name} löschen und LosOS installieren?",
  },
  "newPcs.erase.body": {
    en: "Everything on the disks of this PC is lost.",
    sk: "Všetko na diskoch tohto počítača sa stratí.",
    de: "Alles auf den Festplatten dieses PCs geht verloren.",
  },
  "newPcs.erase.from": { en: "Take the settings of", sk: "Prevziať nastavenia zariadenia", de: "Einstellungen übernehmen von" },
  "newPcs.erase.none": {
    en: "No box has an image ready yet.",
    sk: "Zatiaľ nemá obraz pripravený žiadne zariadenie.",
    de: "Noch keine Box hat ein Image bereit.",
  },
  "newPcs.erase.submit": { en: "Erase and install", sk: "Vymazať a nainštalovať", de: "Löschen und installieren" },
});
