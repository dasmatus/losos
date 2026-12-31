import { defineMessages } from "./define";

/* The LosOS app inside Telegram (admin-ui/app/src/telegram). */

export default defineMessages({
  "telegram.switchBox": { en: "Switch box", sk: "Prepnúť zariadenie", de: "Box wechseln" },
  "telegram.type": {
    en: "The box's name on this network, or its public address. You sign in at LosOS Login next.",
    sk: "Názov zariadenia v tejto sieti alebo jeho verejná adresa. Potom sa prihlásite cez LosOS Login.",
    de: "Der Name der Box in diesem Netzwerk oder ihre öffentliche Adresse. Danach meldest du dich mit LosOS Login an.",
  },
  "telegram.address": {
    en: "Telegram opens a box only at an https address.",
    sk: "Telegram otvorí zariadenie len na adrese https.",
    de: "Telegram öffnet eine Box nur unter einer https-Adresse.",
  },
  "telegram.silent.near": {
    en: "Telegram also needs the box's certificate installed on this device. If it does not accept that, use the box's public address.",
    sk: "Telegram potrebuje aj certifikát zariadenia nainštalovaný tu. Ak ho neprijme, použite verejnú adresu zariadenia.",
    de: "Telegram braucht außerdem das Zertifikat der Box auf diesem Gerät. Nimmt es das nicht an, nutze die öffentliche Adresse der Box.",
  },
  "telegram.silent.far": {
    en: "A public address answers only while the box is connected to its edge.",
    sk: "Verejná adresa odpovedá, len kým je zariadenie pripojené k svojej bráne.",
    de: "Eine öffentliche Adresse antwortet nur, solange die Box mit ihrem Edge verbunden ist.",
  },
});
