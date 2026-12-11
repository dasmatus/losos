/* Keyword and regex lists, EN/DE/SK, for every category. Text is matched
 * case- and diacritics-insensitively (NFD + strip combining marks),
 * normalized whitespace, on word boundaries. `findDetails` (IBAN mod-97,
 * card Luhn, birth numbers, documents, SSN): card/iban -> finance,
 * everything else -> personal. Precedence when several match:
 * credentials, legal, health, personal, finance, employment, tax. */

import { findDetails } from "../../lib/sensitive";
import type { Category } from "./detector";

export type Lang = "en" | "de" | "sk";

export const CATEGORIES: Category[] = [
  "tax",
  "finance",
  "personal",
  "employment",
  "health",
  "credentials",
  "legal",
];

export const PRECEDENCE: Category[] = [
  "credentials",
  "legal",
  "health",
  "personal",
  "finance",
  "employment",
  "tax",
];

export function normalizeText(text: string): string {
  return text
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/\s+/gu, " ")
    .trim();
}

/* ------------------------------------------------------------ keywords */

export const KEYWORDS: Record<Category, Record<Lang, string[]>> = {
  tax: {
    en: [
      "tax", "taxes", "income tax", "corporate tax", "sales tax", "value added tax", "vat", "tax return",
      "tax declaration", "tax assessment", "tax audit", "tax office", "tax authority", "tax id", "tax number",
      "vat number", "vat registration", "tax payment", "tax bill", "taxable income", "tax liability", "tax deduction",
      "tax refund", "tax arrears",
    ],
    de: [
      "steuer", "steuern", "steuerlich", "einkommensteuer", "körperschaftsteuer", "gewerbesteuer", "umsatzsteuer",
      "mehrwertsteuer", "lohnsteuer", "steuererklärung", "steuererklärungen", "steuerbescheid", "steuernummer",
      "steueridentifikationsnummer", "steuervorauszahlung", "steuerzahlung", "steuerbescheinigung", "steuerhinterziehung",
      "steuerprüfung", "steuerschuld", "steuernachzahlung", "steuerrückerstattung", "vorsteuer", "ust", "mwst",
      "finanzamt", "finanzbehörde",
    ],
    sk: [
      "daň", "dane", "daňový", "daňová", "daňové", "daňovník", "daňové priznanie", "daňového priznania",
      "daňový úrad", "daňová správa", "daňový kontrolór", "daňový inšpektor", "daňový odpočet", "daňová povinnosť",
      "daňová sadzba", "sadzba dph", "dph", "základ dane", "základ dph", "daň na príjem", "daň z príjmu", "daň z príjmov",
      "korporátna daň", "spotrebná daň", "zrážková daň", "preddavky na daň",
    ],
  },

  finance: {
    en: [
      "salary", "salaries", "wage", "wages", "pay", "payslip", "pay slip", "income", "earnings", "compensation",
      "bonus", "payroll", "bank account", "bank account number", "account number", "account details", "iban", "swift",
      "bic", "credit card", "card number", "debit card", "payment details", "card details", "loan", "mortgage", "debt",
      "credit", "credit score", "investment", "shares", "bank statement", "transaction", "payment", "money transfer",
    ],
    de: [
      "gehalt", "lohn", "lohnzettel", "gehaltsabrechnung", "lohnabrechnung", "vergütung", "einkommen", "verdienst",
      "bonus", "konto", "kontoverbindung", "kontonummer", "kontodaten", "kontoinhaber", "kontoauszug", "kontoauszüge",
      "bankkonto", "bank", "bankverbindung", "iban", "bic", "swift", "bankleitzahl", "kreditkarte", "kreditkartennummer",
      "zahlungskarte", "zahlungsdaten", "kartennummer", "kartendaten", "kredit", "kreditauskunft", "schulden",
      "darlehen", "hypothek", "investition", "wertpapier", "aktien", "anleihe", "überweisung", "zahlung",
    ],
    sk: [
      "výplata", "mzda", "mzdy", "plat", "platy", "prémia", "odmena", "bonus", "provízia", "čistá mzda",
      "hrubá mzda", "čistá výplata", "hrubá výplata", "výplatná páska", "bankový účet", "číslo účtu", "údaje o účte",
      "vlastník účtu", "výpis z účtu", "banka", "bankové spojenie", "iban", "bic", "swift", "kreditná karta",
      "číslo karty", "debetná karta", "platobná karta", "platobné údaje", "údaje karty", "kredit", "dlh", "úver",
      "hypotéka", "investícia", "cenné papiere", "akcie", "dlhopis", "prevod", "platba", "prevod peňazí",
    ],
  },

  personal: {
    en: [
      "personal data", "personal information", "personal details", "name", "full name", "first name", "last name",
      "address", "home address", "street address", "postcode", "phone number", "mobile number", "email address",
      "date of birth", "birth date", "place of birth", "id card", "identity card", "id number", "national id",
      "passport", "passport number", "driver's license", "driver's licence", "social security number", "ssn",
      "birth number",
    ],
    de: [
      "personenbezogene daten", "personenbezogene informationen", "persönliche daten", "name", "vorname", "nachname",
      "adresse", "wohnadresse", "straße", "postleitzahl", "telefonnummer", "handynummer", "e-mail-adresse",
      "geburtsdatum", "geburtsort", "personalausweis", "ausweisnummer", "reisepass", "passnummer", "führerschein",
      "führerscheinnummer", "krankenversichertennummer", "sozialversicherungsnummer", "steueridentifikationsnummer",
    ],
    sk: [
      "osobné údaje", "osobné informácie", "meno", "krstné meno", "priezvisko", "adresa", "trvalé bydlisko",
      "poštové smerovacie číslo", "psč", "telefónne číslo", "mobilné číslo", "e-mailová adresa", "dátum narodenia",
      "miesto narodenia", "občiansky preukaz", "číslo občianskeho preukazu", "číslo op", "cestovný pas", "pasové číslo",
      "vodičský preukaz", "rodné číslo", "číslo poistence",
    ],
  },

  employment: {
    en: [
      "employment", "contract", "employment contract", "employee", "employer", "hr", "human resources", "personnel", "payroll",
      "salary", "wages", "payslip", "pay slip", "bonus", "performance review", "appraisal", "disciplinary",
      "disciplinary action", "grievance", "complaint", "termination", "dismissal", "firing", "layoff", "resignation",
      "notice period", "probation period", "contract termination", "hiring", "recruitment", "job offer", "sick leave",
      "vacation", "maternity leave", "paternity leave",
    ],
    de: [
      "arbeit", "vertrag", "arbeitsvertrag", "beschäftigung", "angestellter", "mitarbeiter", "mitarbeiterin", "arbeitgeber",
      "arbeitnehmer", "personal", "personalabteilung", "personalakte", "lohnabrechnung", "lohnzettel", "gehalt",
      "gehaltsabrechnung", "lohn", "vergütung", "bonus", "überstunden", "kündigung", "kündigungsfrist",
      "kündigungsschreiben", "abmahnung", "verwarnung", "disziplinarverfahren", "beschwerde", "entlassung",
      "probezeit", "leistungsbewertung", "beurteilung", "arbeitszeugnis", "stellenangebot", "bewerbung", "arbeitszeit",
      "krankschreibung", "krankschein", "elternzeit",
    ],
    sk: [
      "zmluva", "pracovná zmluva", "pracovný pomer", "zamestnanec", "zamestnávateľ", "zamestnanie", "hr", "ľudské zdroje",
      "výplata", "mzda", "mzdy", "plat", "výplatná páska", "prémia", "odmena", "bonus", "nadčasy", "výpoveď",
      "vypovedná doba", "výpoveď z práce", "odstúpenie", "prepustenie", "ukončenie zamestnania", "kárne opatrenie",
      "pokuta", "sťažnosť", "námietka", "hodnotenie", "hodnotenie zamestnanca", "výkonnosť", "pracovná referencia",
      "ponuka zamestnania", "pohovor", "pracovný čas", "lekárske voľno", "dovolenka", "materská", "rodičovská",
    ],
  },

  health: {
    en: [
      "diagnosis", "diagnoses", "diagnosed", "medical diagnosis", "health data", "health information", "health record",
      "medical record", "patient record", "patient data", "medical history", "prescription", "prescribed medication",
      "medication", "treatment", "therapy", "therapist", "psychotherapy", "psychiatry", "psychologist", "mental health",
      "depression", "anxiety", "antidepressant", "disability", "disease", "illness", "cancer", "diabetes", "hiv",
      "pregnancy", "pregnant", "blood test", "test result", "test results", "lab result", "doctor", "physician",
      "hospital", "clinic", "surgery", "operation", "vaccination",
    ],
    de: [
      "diagnose", "diagnosen", "diagnostiziert", "krankheit", "erkrankung", "gesundheitsdaten", "krankenakte",
      "patientenakte", "patientendaten", "krankengeschichte", "rezept", "verschreibung", "medikament", "medikamente",
      "behandlung", "therapie", "psychotherapie", "psychiatrie", "psychologe", "psychische gesundheit", "depression",
      "angst", "antidepressiva", "behinderung", "krebs", "diabetes", "hiv", "schwangerschaft", "schwanger",
      "bluttest", "blutuntersuchung", "blutwerte", "testergebnis", "testergebnisse", "blutdruck", "arzt", "ärztin",
      "krankenhaus", "klinik", "krankenkasse", "krankenschein", "krankschreibung", "operation", "impfung",
      "krankgeschrieben", "burnout",
    ],
    sk: [
      "diagnóza", "diagnózy", "diagnostikované", "zdravotné údaje", "zdravotné informácie", "lekárska správa",
      "pacientsky záznam", "karta pacienta", "liečenie", "terapia", "psychoterapia", "psychiatria", "psycholog",
      "duševné zdravie", "depresia", "úzkosť", "antidepresíva", "zdravotná porucha", "chronické ochorenie",
      "rakovina", "cukrovka", "diabetes", "hiv", "tehotenstvo", "tehotná", "krvný test", "krvné testy",
      "výsledky testov", "výsledky krvných testov", "krvný tlak", "lekár", "lekárnička", "nemocnica", "klinika",
      "operácia", "ošetrenie", "očkovanie", "vakcína", "na PN",
    ],
  },

  credentials: {
    en: [
      "password", "passwords", "passwd", "pwd", "passphrase", "passcode", "pin", "pin number", "pin code", "otp",
      "one-time code", "verification code", "security code", "login", "log in", "sign in", "login credentials",
      "login details", "credentials", "api key", "api secret", "secret key", "private key", "access token", "refresh token",
      "auth token", "bearer token", "session token", "client secret", "recovery code", "backup code", "2fa", "mfa",
      "seed phrase", "recovery phrase", "master password", "admin password", "root password", "wifi password",
    ],
    de: [
      "passwort", "passwörter", "kennwort", "passphrase", "pin", "pin-nummer", "pin-code", "einmalcode",
      "bestätigungscode", "sicherheitscode", "otp", "2fa", "mfa", "zugangsdaten", "anmeldedaten", "logindaten",
      "login", "anmeldung", "benutzername", "benutzerkennung", "api key", "api-schlüssel", "zugangsschlüssel",
      "zugangstoken", "zugriffstoken", "bearer token", "privater schlüssel", "geheimschlüssel", "client secret",
      "wiederherstellungscode", "backup-code", "sicherungscode", "wiederherstellungsphrase", "master password",
      "admin-passwort", "root-passwort", "wifi-passwort",
    ],
    sk: [
      "heslo", "hesla", "hesiel", "heslová fráza", "passcode", "pin", "pin kód", "overovací kód", "bezpečnostný kód",
      "jednorazový kód", "otp", "2fa", "mfa", "prihlasovacie údaje", "prihlasovacie meno", "meno používateľa",
      "používateľské meno", "api kľúč", "api key", "prístupový kľúč", "prístupový kód", "prístupový token",
      "autentifikačný token", "bearer token", "súkromný kľúč", "tajný kľúč", "client secret", "recovery kód",
      "zálohový kód", "obnovovací kód", "seed phrase", "hlavné heslo", "admin heslo", "root heslo", "wifi heslo",
    ],
  },

  legal: {
    en: [
      // confidentiality
      "nda", "non-disclosure agreement", "non disclosure agreement", "confidentiality agreement", "confidentiality",
      "confidential", "confidential information", "confidential document", "secrecy agreement", "protective order",
      "legal advice", "legal opinion", "privileged communication", "work product", "litigation strategy",
      "proprietary information",
      // trade secret
      "trade secret", "trade secrets", "commercial secret", "business secret", "secret formula", "secret recipe",
      "know-how", "intellectual property", "patent", "copyright infringement", "trademark",
      // merger / acquisition / insider
      "merger", "acquisition", "takeover", "buyout", "m&a", "insider", "insider trading", "insider information",
      "inside information", "material nonpublic", "mnpi", "non-public information", "due diligence", "data room",
      "merger agreement", "acquisition agreement", "purchase agreement", "board meeting", "shareholder", "ipo",
      // lawyer
      "lawyer", "attorney", "legal counsel", "counsel", "solicitor", "barrister", "law firm", "notary",
      "attorney-client privilege", "settlement agreement", "non-compete", "injunction",
      // criminal record
      "criminal record", "criminal records", "criminal history", "criminal background", "background check", "police check",
      "police report", "police investigation", "arrest record", "arrested", "arrest", "conviction", "convicted",
      "criminal charge", "offense", "offence", "felony", "misdemeanor", "probation", "sentence", "sentenced",
      "prosecution", "prosecutor", "defendant", "court case", "trial", "subpoena", "warrant", "testimony", "evidence",
      // divorce / custody / adoption / family
      "divorce", "separation", "legal separation", "annulment", "alimony", "spousal support", "child support", "custody",
      "child custody", "custody dispute", "custody order", "parenting plan", "visitation", "guardianship", "adoption",
      "adoption proceedings", "foster", "family court", "family law", "family matter", "family matters", "marital dispute",
      // union
      "union", "union member", "union membership", "union dues", "trade union", "labor union", "labour union",
      "collective bargaining", "collective agreement", "shop steward", "strike",
      // sexual orientation / gender
      "sexual orientation", "sexual preference", "gay", "lesbian", "bisexual", "homosexual", "queer", "lgbt", "lgbtq",
      "transgender", "nonbinary", "non-binary", "gender identity", "same-sex", "civil partnership",
      // religion
      "religion", "religious", "religious belief", "religious views", "religious affiliation", "faith", "denomination",
      "church", "mosque", "synagogue", "temple", "catholic", "protestant", "muslim", "jewish", "judaism", "hindu",
      "sikh", "buddhist", "atheist",
      // political opinions
      "political views", "political opinions", "political beliefs", "political affiliation", "political orientation",
      "political ideology", "political party", "party membership", "voter registration", "voting record",
      "voting intention", "campaign donation", "election", "campaign", "activism",
      // ethnic origin
      "ethnic origin", "ethnicity", "ethnic background", "ethnic heritage", "ethnic identity", "ethnic group",
      "national origin", "nationality", "nation of origin", "country of origin", "country of birth", "ancestry",
      "family origin", "race", "racial origin", "skin color", "skin colour", "romani", "roma", "indigenous",
      "immigrant", "migration background", "migrant",
      // genetic / biometric
      "genetic or biometric data", "genetic data", "genetic information", "genetic test", "genetic testing", "genetic analysis", "genetic marker",
      "genetic profile", "genetic sequence", "dna", "dna test", "dna profile", "dna sample", "genome", "chromosome",
      "biometric data", "biometrics", "biometric identifier", "biometric identification", "biometric verification",
      "biometric authentication", "biometric record", "biometric scan", "biometric template", "fingerprint",
      "fingerprint scan", "facial recognition", "face scan", "iris scan", "retina scan", "voiceprint",
      "voice recognition",
      // banking secrecy
      "banking secrecy", "bank secrecy", "banking secret", "bank secret", "banking confidentiality", "account secrecy",
      "account confidentiality", "client confidentiality", "customer confidentiality", "deposit secrecy",
      "transaction confidentiality", "bank examination", "bank supervision",
    ],
    de: [
      // confidentiality
      "nda", "geheimhaltungsvereinbarung", "vertraulichkeitsvereinbarung", "geheimhaltung", "vertraulichkeit",
      "vertraulich", "vertrauliche information", "vertrauliche unterlagen", "verschwiegenheit", "verschwiegenheitspflicht",
      "schweigepflicht", "vertraulichkeitsklausel", "geheimhaltungsklausel", "rechtlicher rat", "rechtsberatung",
      "rechtsgutachten", "anwaltskommunikation",
      // trade secrets
      "betriebsgeheimnis", "betriebsgeheimnisse", "firmengeheimnis", "geschäftsgeheimnis", "unternehmensgeheimnis",
      "kundengeheimnis", "know-how", "formel", "produktionsformel", "patent", "patentanmeldung", "urheberrecht",
      "markenrecht",
      // merger / acquisition / insider
      "übernahme", "übernahmevertrag", "übernahmeangebot", "akquisition", "akquisitionsvertrag", "akquisitionsziel",
      "fusion", "fusionsvertrag", "zusammenschluss", "verschmelzung", "m&a", "beteiligung", "insider", "insiderhandel",
      "insiderinformation", "insiderinformationen", "innere information", "nichtöffentliche information",
      "nicht veröffentlichte information", "due diligence", "datenraum", "kaufvertrag", "vorstandssitzung",
      "aktionärsversammlung", "aktienkauf", "aktienverkauf", "embargo",
      // lawyer
      "anwalt", "anwälte", "rechtsanwalt", "rechtsanwälte", "anwaltin", "rechtsanwältin", "kanzlei", "rechtskanzlei",
      "anwaltskanzlei", "rechtsbeistand", "rechtsvertreter", "prozessvertreter", "verteidiger", "staatsanwalt", "notar",
      "mandant", "mandantengeheimnis", "anwaltsgeheimnis", "vergleich", "wettbewerbsverbot", "einstweilige verfügung",
      // criminal record
      "führungszeugnis", "vorbestraft", "vorstrafe", "vorstrafen", "strafregister", "strafregisterauszug",
      "strafregisterauskunft", "verurteilt", "verurteilung", "anklage", "strafanzeige", "ermittlung", "ermittlungen",
      "ermittlungsverfahren", "strafverfahren", "strafprozess", "haft", "gefängnis", "strafe", "freiheitsstrafe",
      "bewährung", "geldstrafe", "zeuge", "zeugenaussage", "beweismittel", "haftbefehl",
      // divorce / custody / adoption / family
      "scheidung", "scheidungsverfahren", "scheidungsklage", "trennung", "eheliche trennung", "lebenstrennung",
      "scheidungsurteil", "alimente", "unterhalt", "kindesunterhalt", "ehegattenunterhalt", "unterhaltsklage",
      "sorgerecht", "elterliche sorge", "gemeinsame sorge", "alleinige sorge", "kindschaftssache", "umgangsrecht",
      "kindeswohl", "adoption", "adoptionsverfahren", "adoptionsantrag", "adoptionsbeschluss", "adoptionsurkunde",
      "pflegekind", "pflegefamilie", "familiengericht", "familienrecht", "familiensache", "familienkonflikt",
      // union
      "gewerkschaft", "gewerkschaftsmitglied", "gewerkschaftsmitgliedschaft", "gewerkschaftsbeitrag", "betriebsrat",
      "personalrat", "streik", "tarifvertrag", "kollektivvertrag", "kollektivvereinbarung", "arbeitskampf",
      // sexual orientation / gender
      "sexuelle orientierung", "gay", "schwul", "lesbisch", "lesbian", "bisexuell", "homosexuell", "homosexualität",
      "heterosexuell", "queer", "lgbt", "transgender", "nichtbinär", "gender", "geschlechtsidentität", "genderidentität",
      "registrierte partnerschaft", "lebenspartnerschaft",
      // religion
      "religion", "religiös", "religiöse überzeugung", "religionszugehörigkeit", "konfession", "glaube", "kirche",
      "kapelle", "pfarrer", "priester", "rabbiner", "imam", "moschee", "synagoge", "tempel", "katholisch",
      "protestantisch", "evangelisch", "lutherisch", "muslim", "islam", "jude", "jüdisch", "judentum", "hindu", "sikh",
      "buddhistisch", "atheist",
      // political opinions
      "politische meinung", "politische ansichten", "politische überzeugung", "politische zugehörigkeit",
      "politische orientierung", "politische ideologie", "partei", "parteimitgliedschaft", "wählerverzeichnis",
      "wahlverhalten", "wahlentscheidung", "wahlabsicht", "wahlkampfspende", "wahlkampf", "aktivismus",
      // ethnic origin
      "ethnische herkunft", "ethnischer hintergrund", "ethnische zugehörigkeit", "ethnizität", "ethnische identität",
      "ethnische gruppe", "nationale herkunft", "nationalität", "staatsangehörigkeit", "abstammung", "herkunftsland",
      "geburtsland", "familienherkunft", "rasse", "hautfarbe", "sinti", "roma", "einwanderer", "migrationshintergrund",
      // genetic / biometric
      "genetische oder biometrische daten", "genetische daten", "genetische informationen", "genetischer test", "genetische analyse", "genetischer marker",
      "genetisches profil", "genetische sequenz", "dna", "dna-test", "dna-profil", "dna-stichprobe", "genom",
      "chromosom", "biometrische daten", "biometrie", "biometrische kennung", "biometrische identifizierung",
      "biometrische verifizierung", "biometrische authentifizierung", "biometrische vorlage", "fingerabdruck",
      "fingerabdrücke", "gesichtserkennung", "irisscan", "stimmprofil", "stimmerkennung",
      // banking secrecy
      "bankgeheimnis", "bankengeheimnis", "kontogeheimnis", "kontodaten-geheimnis", "kontoauskunftsgeheimnis",
      "depotgeheimnis", "versicherungsgeheimnis", "kreditnehmerdaten", "kundengeheimnis", "bankvertraulichkeit",
      "kontoauskunft", "kontoauszüge", "kontodaten", "bankprüfung", "bankaufsicht", "bankenaufsicht",
    ],
    sk: [
      // confidentiality
      "nda", "dohoda o mlčanlivosti", "zmluva o mlčanlivosti", "mlčanlivosť", "zmluva o zachovávaní mlčanlivosti",
      "dôvernosť", "dôverné informácie", "dôverný dokument", "tajnosť", "právne poradenstvo", "právna rada",
      "právne stanovisko", "privilegovaná komunikácia", "zákaz zverejnenia", "tajné",
      // trade secrets
      "obchodné tajomstvo", "obchodné tajomstvá", "komerčné tajomstvo", "firemné tajomstvo", "podnikové tajomstvo",
      "tajný vzorec", "tajný recept", "know-how", "duševné vlastníctvo", "patent", "autorské právo", "ochranná známka",
      // merger / acquisition / insider
      "fúzia", "akvizícia", "prevzatie", "prevzatie spoločnosti", "odkúpenie", "nadobudnutie", "m&a",
      "spoločné podnikanie", "účasť", "insider", "insider obchodovanie", "insider informácie", "neverejné informácie",
      "nezverejnené informácie", "materiálne neverejné informácie", "due diligence", "dátová miestnosť", "kúpna zmluva",
      "fúzna zmluva", "zmluva o fúzii", "zmluva o akvizícii", "schôdza predstavenstva", "valné zhromaždenie",
      "akcionár", "nákup akcií", "predaj akcií",
      // lawyer
      "advokát", "advokáti", "advokátka", "právnik", "právnička", "kancelária advokáta", "právna kancelária",
      "advokátska kancelária", "poradca", "obhájca", "súdny zástupca", "žalobca", "žalovaný", "prokurátor", "notár",
      "mlčanlivosť", "dohoda o vyrovnaní", "zákaz konkurencie", "súdny príkaz",
      // criminal record
      "register trestov", "výťažok z registra trestov", "výpis z registra trestov", "trestný register", "odsúdený",
      "odsúdenie", "predvolanie", "obvinenie", "obvinený", "trestné stíhanie", "trestný oznam", "trestný čin",
      "trestná vec", "väzenie", "trest", "pokuta", "svedok", "svedectvo", "dôkazy", "dôkaz", "zatknutie", "zatknutý",
      // divorce / custody / adoption / family
      "rozvod", "rozvodné konanie", "rozchod", "rozlučka", "rozlukový rok", "manželský konflikt", "rodinný konflikt",
      "právny rozvod", "alimenty", "výživné", "výživné na dieťa", "výživné pre deti", "opatrovné výživné",
      "opatrovníctvo", "opatrovníctvo detí", "opatrovník", "opatrovníčka", "peča o deti", "starostlivosť",
      "zdieľaná starostlivosť", "výlučná starostlivosť", "rodičovské právo", "navštevné právo", "adopcia", "adopcie",
      "adopčné konanie", "adoptívne rodičia", "adoptívne dieťa", "náhradná starostlivosť", "rodinný súd",
      "rodinné právo", "rodinná vec", "rodinný spor",
      // union
      "odbory", "odborové", "odborové príslušníctvo", "odborový člen", "odborová členskosť", "odborová organizácia",
      "odborové združenie", "odborový zástupca", "odborové príspevky", "kolektívna zmluva", "tarifná zmluva",
      "štrajk",
      // sexual orientation / gender
      "sexuálna orientácia", "sexuálna preferencia", "gay", "lesbička", "lesbicky", "lesbian", "bisexuálny",
      "homosexuálny", "homosexualita", "queer", "lgbt", "lgbtq", "transgender", "nebinárny", "nebinárna", "gender",
      "identita pohlavia", "genderová identita", "registrované partnerstvo",
      // religion
      "náboženstvo", "náboženské", "náboženské presvedčenie", "náboženské názory", "náboženská príslušnosť",
      "náboženská praxe", "konfesia", "viera", "kresťanský", "cirkev", "kostol", "kaplnka", "farár", "kňaz", "rabín",
      "imám", "mešita", "synagóga", "chrám", "katolík", "katolíčka", "katolícky", "evanjelik", "pravoslávny",
      "moslim", "islam", "žid", "židovský", "judaizmus", "hinduista", "sikh", "budhista", "ateista",
      // political opinions
      "politické názory", "politické presvedčenie", "politické postoje", "politická orientácia", "politická príslušnosť",
      "politická ideológia", "politická strana", "politické strany", "členstvo v strane", "príslušnosť ku strane",
      "voľičský register", "volebný zoznam", "volebné rozhodnutie", "volebná kampaň", "volebný príspevok",
      "politický príspevok", "aktivizmus", "aktivista", "aktivistka",
      // ethnic origin
      "etnický pôvod", "etnická príslušnosť", "etnická identita", "etnická skupina", "etnická menšina", "národný pôvod",
      "národnosť", "štátna príslušnosť", "krajina pôvodu", "krajina narodenia", "rodinný pôvod", "rasa",
      "farba pokožky", "romovia", "roma", "cigán", "sinti", "migrant", "utečenec", "azylant",
      // genetic / biometric
      "genetické alebo biometrické údaje", "genetické údaje", "genetické informácie", "genetický test", "genetická analýza", "genetický marker",
      "genetický profil", "genetická sekvencia", "genetická mutácia", "dna", "dna test", "dna profil", "dna vzorka",
      "génom", "chromozóm", "biometrické údaje", "biometria", "biometrický identifikátor", "biometrická identifikácia",
      "biometrická verifikácia", "biometrická autentizácia", "biometrický záznam", "biometrický sken", "biometrická vzorka",
      "odtlačok prsta", "odtlačky prstov", "snímač odtlačkov", "rozpoznávanie tváre", "skenovanie tváre",
      "hlasový profil", "rozpoznávanie hlasu",
      // banking secrecy
      "bankové tajomstvo", "banková mlčanlivosť", "banková dôvernosť", "dôvernosť banky", "mlčanlivosť banky",
      "povinnosť mlčanlivosti", "údaje o účte", "číslo účtu", "výpisy z účtu", "výpis z účtu", "kreditná informácia",
      "bankové záznamy", "banková kontrola", "bankový dozor",
    ],
  
  },
};

/* ----------------------------------------------------------- patterns */

/* Extra regexes per language (matching runs on normalized, lowercased,
 * diacritic-stripped text; word boundaries are added). Sources must be
 * diacritic-free. */
export const PATTERNS: Record<Category, Record<Lang, string[]>> = {
  tax: {
    en: [
      "vat\\s*(?:number|id|no|code|registration)",
      "tax\\s+(?:return|refund|audit|office|authority|payment|bill|assessment)",
      "income\\s+tax|corporate\\s+tax|sales\\s+tax|value\\s+added\\s+tax",
    ],
    de: [
      "(?:umsatzsteuer|mehrwertsteuer|steuer)(?:nummer|identifikationsnummer|id|konto)",
      "finanzamt",
      "steuererklarung",
      "steuernachzahlung|steuerrueckerstattung",
    ],
    sk: ["danove\\s+priznanie", "danovy\\s+urad", "(?:cislo|kod|registracia)\\s+dph", "dph\\s*(?:cislo|kod)", "dan\\s+z\\s+prijmu"],
  },
  finance: {
    en: ["iban", "bank\\s+account(?:\\s+number|\\s+details)?", "card\\s+(?:number|details|ending)", "payslip", "bank\\s+statement"],
    de: ["iban", "kontonummer", "kontoauszug", "lohnzettel", "kreditkartennummer"],
    sk: ["iban", "cislo\\s+uctu", "vypis\\s+z\\s+uctu", "vyplatna\\s+paska", "cislo\\s+karty"],
  },
  personal: {
    en: ["date\\s+of\\s+birth", "passport\\s+number", "id\\s+card\\s+number", "social\\s+security\\s+number", "home\\s+address"],
    de: ["geburtsdatum", "ausweisnummer", "personalausweis", "sozialversicherungsnummer", "wohnadresse"],
    sk: ["datum\\s+narodenia", "cislo\\s+obcianskeho\\s+preukazu", "obciansky\\s+preukaz", "rodne\\s+cislo", "trvale\\s+bydlisko"],
  },
  employment: {
    en: ["notice\\s+period", "performance\\s+review", "disciplinary\\s+(?:action|hearing|meeting)", "termination\\s+(?:letter|notice)", "employment\\s+contract"],
    de: ["kundigung(?:sfrist|sschreiben)?", "leistungsbewertung", "disziplinarverfahren", "abmahnung", "arbeitsvertrag"],
    sk: ["vypovedna\\s+doba", "vypoved", "hodnotenie\\s+zamestnanca", "karne\\s+opatrenie", "pracovna\\s+zmluva"],
  },
  health: {
    en: ["diagnosed\\s+with", "diagnosis\\s+(?:of|:)", "blood\\s+test", "test\\s+results", "medical\\s+record"],
    de: ["diagnostiziert\\s+mit", "diagnose\\s*:", "bluttest", "krankenakte", "verschrieben"],
    sk: ["diagnostikovany", "diagnostikovane", "diagnoza\\s*:", "krvny\\s+test", "lekarska\\s+sprava"],
  },
  credentials: {
    en: [
      "password\\s*(?:is|was|:|=)\\s*\\S+",
      "pin\\s*(?:is|was|:|=)\\s*\\d+",
      "api[ -]?key\\s*(?:is|was|:|=)\\s*\\S+",
      "(?:access|secret|private|auth(?:entication)?|bearer)\\s+(?:token|key|code)\\s*(?:is|was|:|=)\\s*\\S+",
    ],
    de: [
      "passwort\\s*(?:lautet|ist|war|:|=)\\s*\\S+",
      "pin\\s*(?:lautet|ist|war|:|=)\\s*\\d+",
      "api[ -]?(?:key|schlussel)\\s*(?:lautet|ist|war|:|=)\\s*\\S+",
      "zugangsdaten\\s*(?:lauten|sind|:|=)",
    ],
    sk: [
      "heslo\\s*(?:je|bol|bolo|:|=)\\s*\\S+",
      "pin\\s*(?:je|bol|:|=)\\s*\\d+",
      "api[ -]?kluc\\s*(?:je|bol|:|=)\\s*\\S+",
      "prihlasovacie\\s+udaje\\s*(?:su|:|=)",
    ],
  },
  legal: {
    en: ["non[- ]disclosure(?:\\s+agreement)?", "privileged\\s+communication", "criminal\\s+record", "family\\s+court", "signed\\s+(?:an\\s+)?nda"],
    de: ["geheimhaltungsvereinbarung", "vertraulichkeitsvereinbarung", "fuehrungszeugnis", "fuhrungszeugnis", "familiengericht", "mandantengeheimnis"],
    sk: ["dohoda\\s+o\\s+mlcanlivosti", "register\\s+trestov", "rodinny\\s+sud", "obchodne\\s+tajomstvo"],
  },
};

/* ------------------------------------------------------------- matching */

function escapeRegExp(s: string): string {
  return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

const BOUNDARY_LEFT = "(?<![\\p{L}\\p{N}_])";
const BOUNDARY_RIGHT = "(?![\\p{L}\\p{N}_])";

function keywordRegex(kw: string): RegExp | null {
  const n = normalizeText(kw);
  if (n === "") return null;
  const body = escapeRegExp(n).replace(/ /g, "\\s+");
  return new RegExp(`${BOUNDARY_LEFT}${body}${BOUNDARY_RIGHT}`, "iu");
}

function patternRegex(source: string): RegExp | null {
  if (source.trim() === "") return null;
  return new RegExp(`${BOUNDARY_LEFT}(?:${source})${BOUNDARY_RIGHT}`, "iu");
}

const keywordMatchers: Record<Category, RegExp[]> = {} as Record<Category, RegExp[]>;
const patternMatchers: Record<Category, RegExp[]> = {} as Record<Category, RegExp[]>;

for (const category of CATEGORIES) {
  const kw = KEYWORDS[category];
  const pt = PATTERNS[category];
  keywordMatchers[category] = ([] as RegExp[]).concat(
    ...(["en", "de", "sk"] as Lang[]).map((lang) => kw[lang].map(keywordRegex).filter((r): r is RegExp => r !== null)),
  );
  patternMatchers[category] = ([] as RegExp[]).concat(
    ...(["en", "de", "sk"] as Lang[]).map((lang) => pt[lang].map(patternRegex).filter((r): r is RegExp => r !== null)),
  );
}

function categoryMatches(category: Category, normalized: string): boolean {
  for (const re of keywordMatchers[category]) if (re.test(normalized)) return true;
  for (const re of patternMatchers[category]) if (re.test(normalized)) return true;
  return false;
}

/** The strongest matching category, or null. */
export function ruleMatch(text: string): Category | null {
  if (text.trim() === "") return null;
  const normalized = normalizeText(text);
  const found = new Set<Category>();

  for (const category of CATEGORIES) if (categoryMatches(category, normalized)) found.add(category);

  for (const detail of findDetails(text)) {
    if (detail.kind === "card" || detail.kind === "iban") found.add("finance");
    else found.add("personal");
  }

  for (const category of PRECEDENCE) if (found.has(category)) return category;
  return null;
}
