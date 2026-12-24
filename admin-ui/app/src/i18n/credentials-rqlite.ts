import { defineMessages } from "./define";

/* The Credentials pane's words for the two secrets of LosOS Login's
 * database (modules/login-rqlite.nix). */

export default defineMessages({
  "credentials.name.rqlitePassword.title": {
    en: "Sign-in database password",
    sk: "Heslo k databáze prihlasovania",
    de: "Passwort der Anmeldedatenbank",
  },
  "credentials.name.rqlitePassword.detail": {
    en: "Opens the database LosOS Login keeps sessions and second factors in.",
    sk: "Otvára databázu, v ktorej LosOS Login uchováva prihlásenia a druhé faktory.",
    de: "Öffnet die Datenbank, in der LosOS Login Sitzungen und zweite Faktoren aufbewahrt.",
  },
  "credentials.name.rqlitePassword.rotate": {
    en: "Other boxes that share this database would be shut out of it.",
    sk: "Ostatné zariadenia, ktoré túto databázu zdieľajú, by do nej stratili prístup.",
    de: "Andere Boxen, die diese Datenbank teilen, kämen nicht mehr hinein.",
  },
  "credentials.name.rqliteTlsKey.title": {
    en: "Sign-in database encryption key",
    sk: "Šifrovací kľúč databázy prihlasovania",
    de: "Verschlüsselungsschlüssel der Anmeldedatenbank",
  },
  "credentials.name.rqliteTlsKey.detail": {
    en: "This box's own key for encrypting that database's traffic.",
    sk: "Vlastný kľúč tohto zariadenia na šifrovanie komunikácie s touto databázou.",
    de: "Der eigene Schlüssel dieser Box, der den Datenverkehr dieser Datenbank verschlüsselt.",
  },
  "credentials.name.rqliteTlsKey.rotate": {
    en: "Other boxes that share this database would no longer know this one.",
    sk: "Ostatné zariadenia, ktoré túto databázu zdieľajú, by toto už nepoznali.",
    de: "Andere Boxen, die diese Datenbank teilen, würden diese Box nicht mehr kennen.",
  },
});
