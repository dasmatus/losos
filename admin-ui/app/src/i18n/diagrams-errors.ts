import { defineMessages } from "./define";

/* What LosOS Diagrams says when an edit cannot be made. */
export default defineMessages({
  "dg.err.fileNeedsFile": {
    en: "A file card needs a file.",
    sk: "Karta súboru potrebuje súbor.",
    de: "Eine Dateikarte braucht eine Datei.",
  },
  "dg.err.fullOfArrows": {
    en: "This diagram has as many arrows as it can hold.",
    sk: "Tento diagram má najviac šípok, koľko môže mať.",
    de: "Dieses Diagramm hat schon so viele Pfeile, wie es fassen kann.",
  },
  "dg.err.fullOfCards": {
    en: "This diagram has as many cards as it can hold.",
    sk: "Tento diagram má najviac kariet, koľko môže mať.",
    de: "Dieses Diagramm hat schon so viele Karten, wie es fassen kann.",
  },
  "dg.err.linkNeedsAddress": {
    en: "A web page card needs an address.",
    sk: "Karta webovej stránky potrebuje adresu.",
    de: "Eine Webseitenkarte braucht eine Adresse.",
  },
  "dg.err.nameTooLong": {
    en: "That name is too long.",
    sk: "Tento názov je príliš dlhý.",
    de: "Dieser Name ist zu lang.",
  },
  "dg.err.needsName": {
    en: "A diagram needs a name.",
    sk: "Diagram potrebuje názov.",
    de: "Ein Diagramm braucht einen Namen.",
  },
  "dg.err.needsPlace": {
    en: "A card needs a place on the canvas.",
    sk: "Karta potrebuje miesto na plátne.",
    de: "Eine Karte braucht einen Platz auf der Fläche.",
  },
  "dg.err.needsSize": {
    en: "A card needs a width and a height.",
    sk: "Karta potrebuje šírku a výšku.",
    de: "Eine Karte braucht Breite und Höhe.",
  },
  "dg.err.noSuchAlignment": {
    en: "Diagrams does not know that alignment.",
    sk: "Toto zarovnanie Diagramy nepoznajú.",
    de: "Diese Ausrichtung kennt Diagramme nicht.",
  },
  "dg.err.noSuchArrow": {
    en: "That arrow is gone.",
    sk: "Táto šípka už neexistuje.",
    de: "Diesen Pfeil gibt es nicht mehr.",
  },
  "dg.err.noSuchCard": {
    en: "That card is gone.",
    sk: "Táto karta už neexistuje.",
    de: "Diese Karte gibt es nicht mehr.",
  },
  "dg.err.noSuchEnd": {
    en: "An arrow has no such end.",
    sk: "Šípka taký koniec nemá.",
    de: "Ein Pfeil hat kein solches Ende.",
  },
  "dg.err.noSuchKind": {
    en: "Diagrams does not know that kind of card.",
    sk: "Tento druh karty Diagramy nepoznajú.",
    de: "Diese Art Karte kennt Diagramme nicht.",
  },
  "dg.err.noSuchSide": {
    en: "A card has no such side.",
    sk: "Karta takú stranu nemá.",
    de: "Eine Karte hat keine solche Seite.",
  },
  "dg.err.noSuchStyle": {
    en: "Diagrams does not know that style.",
    sk: "Tento štýl Diagramy nepoznajú.",
    de: "Diesen Stil kennt Diagramme nicht.",
  },
  "dg.err.noSuchTemplate": {
    en: "That template is gone.",
    sk: "Táto šablóna už neexistuje.",
    de: "Diese Vorlage gibt es nicht mehr.",
  },
  "dg.err.notACanvas": {
    en: "That file is not a .canvasx or .canvas file.",
    sk: "Tento súbor nie je súbor .canvasx ani .canvas.",
    de: "Diese Datei ist keine .canvasx- oder .canvas-Datei.",
  },
  "dg.err.packedAway": {
    en: "LosOS Cloud packs and opens .canvasx files, and it did not answer.",
    sk: "Súbory .canvasx balí a otvára LosOS Cloud a ten neodpovedal.",
    de: "LosOS Cloud packt und öffnet .canvasx-Dateien und hat nicht geantwortet.",
  },
  "dg.err.notAColor": { en: "That is not a colour.", sk: "Toto nie je farba.", de: "Das ist keine Farbe." },
  "dg.err.notReadable": {
    en: "That is not a diagram Diagrams can read.",
    sk: "Tento diagram sa nedá prečítať.",
    de: "Dieses Diagramm ist nicht lesbar.",
  },
  "dg.err.nothingToCopy": { en: "Nothing is selected.", sk: "Nič nie je vybraté.", de: "Nichts ist ausgewählt." },
  "dg.err.nothingToDelete": { en: "Nothing is selected.", sk: "Nič nie je vybraté.", de: "Nichts ist ausgewählt." },
  "dg.err.nothingToPaste": {
    en: "The clipboard has nothing Diagrams can paste.",
    sk: "Schránka neobsahuje nič, čo by Diagramy vedeli vložiť.",
    de: "Die Zwischenablage enthält nichts, was Diagramme einfügen kann.",
  },
  "dg.err.nothingToRedo": { en: "Nothing to redo.", sk: "Nie je čo zopakovať.", de: "Nichts zu wiederholen." },
  "dg.err.nothingToUndo": { en: "Nothing to undo.", sk: "Nie je čo vrátiť.", de: "Nichts rückgängig zu machen." },
  "dg.err.pickCards": {
    en: "Select one or more cards.",
    sk: "Vyberte jednu alebo viac kariet.",
    de: "Wähle eine oder mehrere Karten.",
  },
  "dg.err.pickTwo": {
    en: "Select at least two cards.",
    sk: "Vyberte aspoň dve karty.",
    de: "Wähle mindestens zwei Karten.",
  },
  "dg.err.sameCard": {
    en: "An arrow needs two different cards.",
    sk: "Šípka potrebuje dve rôzne karty.",
    de: "Ein Pfeil braucht zwei verschiedene Karten.",
  },
  "dg.err.tooBig": {
    en: "That file is too big to open.",
    sk: "Tento súbor je príliš veľký na otvorenie.",
    de: "Diese Datei ist zu groß zum Öffnen.",
  },
  "dg.err.tooLong": { en: "That text is too long.", sk: "Tento text je príliš dlhý.", de: "Dieser Text ist zu lang." },
  "dg.unopened.again": { en: "Try again", sk: "Skúsiť znova", de: "Erneut versuchen" },
  "dg.unopened.broken": {
    en: "What is in it is not a diagram, or part of it is missing.",
    sk: "Jeho obsah nie je diagram alebo z neho časť chýba.",
    de: "Der Inhalt ist kein Diagramm, oder ein Teil davon fehlt.",
  },
  "dg.unopened.close": { en: "Close", sk: "Zavrieť", de: "Schließen" },
  "dg.unopened.shared": { en: "The shared diagram", sk: "Zdieľaný diagram", de: "Das geteilte Diagramm" },
  "dg.unopened.title": { en: "{name} did not open", sk: "Nepodarilo sa otvoriť: {name}", de: "{name} wurde nicht geöffnet" },
  "dg.unopened.unchanged": { en: "Nothing was written to the file.", sk: "Do súboru sa nič nezapísalo.", de: "An der Datei wurde nichts geändert." },
});
