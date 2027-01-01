/* The rules' strong signals per legal ground and language (rules.ts), for a
 * page whose model is off. Matching runs on lowercased, diacritic-free text
 * with word boundaries added, so sources stay diacritic-free. A plain topic
 * word ("doctor", "bank") is left to the model: alone it proves nothing. */

import type { Category } from "./grounds";

type Language = "en" | "de" | "sk";

/** What is said of a password without giving it: "is wrong", "bolo zmenené". */
enum Said {
  En = "not|no|wrong|incorrect|invalid|expired|required|missing|needed|empty|set|reset|changed|too|the|a|an|in|on|at|only|still|never|always|being|now|it|what|where",
  De = "nicht|kein|falsch|ungultig|abgelaufen|erforderlich|leer|zu|gesetzt|geandert|zuruckgesetzt|noch|immer|nur|das|der|die|ein|eine|im|in|auf|jetzt",
  Sk = "nespravne|nespravny|zle|zly|neplatne|expirovane|potrebne|povinne|prazdne|prilis|nastavene|zmenene|obnovene|stale|uz|len|iba|to|na|v|vo|teraz|ten",
}

export const PATTERNS: Record<Category, Record<Language, string[]>> = {
  health: {
    en: ["diagnosed\\s+with", "my\\s+diagnosis", "medical\\s+records?", "blood\\s+test\\s+results?", "on\\s+antidepressants", "hiv\\s+positive"],
    de: ["diagnostiziert", "meine\\s+diagnose", "krankenakte", "blutwerte", "krankgeschrieben\\s+wegen", "hiv[- ]positiv"],
    sk: ["diagnostikova(?:li|l|la)", "moja\\s+diagnoza", "zdravotn\\w*\\s+dokumentaci\\w*", "vysledk\\w*\\s+krvn\\w*\\s+test\\w*", "som\\s+na\\s+pn", "hiv\\s+pozitivn\\w*"],
  },
  beliefs: {
    en: ["(?:i\\s+am|i'm|she\\s+is|he\\s+is)\\s+(?:gay|lesbian|bisexual|transgender)", "not\\s+out\\s+at\\s+work", "joined\\s+the\\s+union", "my\\s+(?:religion|political\\s+views)", "genetic\\s+test"],
    de: ["(?:ich\\s+bin|sie\\s+ist|er\\s+ist)\\s+(?:schwul|lesbisch|bisexuell|trans)", "in\\s+die\\s+gewerkschaft\\s+eingetreten", "meine\\s+(?:religion|politische\\s+einstellung)", "gentest"],
    sk: ["(?:som|je)\\s+(?:gay|lesba|bisexual\\w*|transrod\\w*)", "vstupil\\w*(?:\\s+som)?\\s+do\\s+odborov", "moje\\s+(?:nabozenstvo|politicke\\s+nazory)", "geneticky\\s+test"],
  },
  criminal: {
    en: ["criminal\\s+record", "(?:was|got)\\s+convicted", "previous\\s+convictions?", "on\\s+probation", "tax\\s+(?:fraud|evasion)", "evad\\w*\\s+(?:the\\s+|our\\s+|my\\s+)?taxes", "money\\s+laundering", "launder\\w*\\s+(?:the\\s+)?money"],
    de: ["vorbestraft", "fuhrungszeugnis", "fuehrungszeugnis", "verurteilt\\s+wegen", "auf\\s+bewahrung", "steuerhinterziehung", "steuerbetrug", "steuern\\s+hinterziehen", "geldwasche"],
    sk: ["regist\\w*\\s+trestov", "vypis\\s+z\\s+registra\\s+trestov", "odsuden\\w*\\s+za", "podmienecne\\s+odsuden\\w*", "trestny\\s+zaznam", "danov\\w*\\s+podvod\\w*", "skrat\\w*\\s+dan\\w*", "pran\\w*\\s+(?:spinavych\\s+)?penazi"],
  },
  identity: {
    en: ["passport\\s+number", "id\\s+card\\s+number", "social\\s+security\\s+number", "birth\\s+number"],
    de: ["ausweisnummer", "reisepassnummer", "sozialversicherungsnummer", "steuer-?id"],
    sk: ["rodn\\w*\\s+cisl\\w*", "cisl\\w*\\s+(?:obciansk\\w*\\s+preukaz\\w*|op|pasu)", "kopi\\w*\\s+obcianskeho\\s+preukazu"],
  },
  banking: {
    en: ["card\\s+(?:number|details)", "cvv", "bank\\s+statement", "account\\s+balance"],
    de: ["kreditkartennummer", "kartennummer", "kontoauszug", "kontostand"],
    sk: ["cisl\\w*\\s+(?:mojej\\s+)?karty", "vypis\\w*\\s+z\\s+uctu", "zostatok\\s+na\\s+ucte"],
  },
  tax: {
    en: ["tax\\s+(?:return|audit|assessment|arrears)", "back\\s+taxes"],
    de: ["steuererklarung", "steuerbescheid", "steuernachzahlung", "betriebsprufung"],
    sk: ["danov\\w*\\s+priznan\\w*", "danov\\w*\\s+kontrol\\w*", "nedoplat\\w*\\s+na\\s+dani", "vyzv\\w*\\s+(?:na\\s+)?doplatenie\\s+dane"],
  },
  secrecy: {
    en: ["(?:nda|non[- ]disclosure\\s+agreement)", "trade\\s+secret", "my\\s+(?:lawyer|attorney)\\s+(?:said|advised|told)", "attorney[- ]client", "privileged\\s+and\\s+confidential"],
    de: ["geheimhaltungsvereinbarung", "betriebsgeheimnis", "geschaftsgeheimnis", "mein\\s+anwalt\\s+(?:sagt|rat)", "mandantengeheimnis"],
    sk: ["dohod\\w*\\s+o\\s+mlcanlivosti", "obchodn\\w*\\s+tajomstv\\w*", "(?:moj|nas)\\s+advokat\\s+(?:radil|povedal|tvrdi)", "advokatsk\\w*\\s+tajomstv\\w*"],
  },
  insider: {
    en: ["(?:merger|acquisition|takeover)\\s+(?:is|isn't|is\\s+not)\\s+(?:public|announced)", "before\\s+the\\s+earnings", "inside\\s+information"],
    de: ["(?:ubernahme|fusion)\\s+ist\\s+noch\\s+nicht\\s+offentlich", "vor\\s+den\\s+quartalszahlen", "insiderinformation"],
    sk: ["(?:akvizicia|fuzia)\\s+(?:este\\s+)?nie\\s+je\\s+verejn\\w*", "pred\\s+zverejnenim\\s+vysledkov", "dovern\\w*\\s+informaci\\w*\\s+o\\s+akciach"],
  },
  credentials: {
    en: [`password\\s*(?:[:=]|(?:is|was)\\s+(?!(?:${Said.En})(?![\\p{L}\\p{N}])))\\s*\\S+`, "(?:login|log[- ]in)\\s*[:=]\\s*\\S+\\s*/\\s*\\S+", "pin\\s*(?:is|was|:|=)\\s*\\d+", `api[ -]?key\\s*(?:[:=]|(?:is|was)\\s+(?!(?:${Said.En})(?![\\p{L}\\p{N}])))\\s*\\S+`, "(?:seed|recovery)\\s+phrase"],
    de: [`passwort\\s*(?:[:=]|(?:lautet|ist|war)\\s+(?!(?:${Said.De})(?![\\p{L}\\p{N}])))\\s*\\S+`, "pin\\s*(?:lautet|ist|war|:|=)\\s*\\d+", "zugangsdaten\\s*(?:lauten|sind|:|=)"],
    sk: [`heslo(?:\\s+(?:na|k|ku|od|do|pre)\\s+\\S+)?\\s*(?:[:=]|(?:je|bolo)\\s+(?!(?:${Said.Sk})(?![\\p{L}\\p{N}])))\\s*\\S+`, "pin\\s*(?:je|bol|:|=)\\s*\\d+", "prihlasovacie\\s+udaje\\s*(?:su|:|=)", "prihlasenie\\s*[:=]\\s*\\S+\\s*/\\s*\\S+"],
  },
};
