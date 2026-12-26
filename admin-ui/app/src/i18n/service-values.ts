import { defineMessages } from "./define";

/* The settings a Store service takes (store/service-values.ts). */
export default defineMessages({
  "serviceValues.port": { en: "The port the service listens on", sk: "Port, na ktorom služba počúva", de: "Der Port, auf dem der Dienst lauscht" },
  "serviceValues.frontPort": { en: "The port your network reaches it on", sk: "Port, na ktorom je dostupná vo vašej sieti", de: "Der Port, unter dem dein Netzwerk ihn erreicht" },
  "serviceValues.command": { en: "Words added to its start command", sk: "Slová pridané k spúšťaciemu príkazu", de: "Wörter, die an den Startbefehl kommen" },
  "serviceValues.TZ": { en: "The time zone, such as Europe/Bratislava", sk: "Časové pásmo, napríklad Europe/Bratislava", de: "Die Zeitzone, etwa Europe/Bratislava" },
  "serviceValues.wrong.name": {
    en: "Use letters, digits and _, and start with a letter.",
    sk: "Použite písmená, číslice a _ a začnite písmenom.",
    de: "Nimm Buchstaben, Ziffern und _ und beginne mit einem Buchstaben.",
  },
  "serviceValues.wrong.cluster": {
    en: "The box does not pass on names like this one, which hold keys to other systems.",
    sk: "Zariadenie takéto názvy neodovzdáva, lebo obsahujú kľúče k iným systémom.",
    de: "Namen wie diesen gibt die Box nicht weiter, weil sie Schlüssel zu anderen Systemen enthalten.",
  },
  "serviceValues.wrong.port": { en: "Must be a number from 1 to 65535.", sk: "Musí byť číslo od 1 do 65535.", de: "Muss eine Zahl von 1 bis 65535 sein." },
  "serviceValues.wrong.sign": { en: "May not contain \" or \\.", sk: "Nesmie obsahovať \" ani \\.", de: "Darf weder \" noch \\ enthalten." },
  "serviceValues.wrong.command": {
    en: "Only letters, digits and the signs _ . / @ : = % + , - in each word.",
    sk: "V každom slove len písmená, číslice a znaky _ . / @ : = % + , -",
    de: "In jedem Wort nur Buchstaben, Ziffern und die Zeichen _ . / @ : = % + , -",
  },
});
