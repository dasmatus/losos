import { defineMessages } from "./define";

/* The binary cache's own page (src/cache-stats/), served by the proxy in
 * tools/ghcr-cache at /stats. */

export default defineMessages({
  "cacheStats.title": { en: "Binary cache", sk: "Binárna cache", de: "Binärcache" },
  "cacheStats.found": { en: "Lookups found", sk: "Nájdené cesty", de: "Gefundene Pfade" },
  "cacheStats.requests": { en: "Requests", sk: "Požiadavky", de: "Anfragen" },
  "cacheStats.known": { en: "Paths remembered", sk: "Zapamätané cesty", de: "Gemerkte Pfade" },
  "cacheStats.since": { en: "Counted since {time}", sk: "Počítané od {time}", de: "Gezählt seit {time}" },
  "cacheStats.uptime": { en: "Running for", sk: "Beží", de: "Läuft seit" },
  "cacheStats.hour": {
    en: "Lookups and downloads in the last hour",
    sk: "Vyhľadania a sťahovania za poslednú hodinu",
    de: "Abfragen und Downloads in der letzten Stunde",
  },
  "cacheStats.hour.start": { en: "An hour ago", sk: "Pred hodinou", de: "Vor einer Stunde" },
  "cacheStats.hour.now": { en: "Now", sk: "Teraz", de: "Jetzt" },
  "cacheStats.lookups": { en: "Lookups", sk: "Vyhľadania", de: "Abfragen" },
  "cacheStats.downloads": { en: "Downloads", sk: "Sťahovania", de: "Downloads" },
  "cacheStats.registry": { en: "Questions to GHCR", sk: "Otázky pre GHCR", de: "Fragen an GHCR" },
  "cacheStats.mix": { en: "All requests", sk: "Všetky požiadavky", de: "Alle Anfragen" },
  "cacheStats.hit": { en: "Found", sk: "Nájdené", de: "Gefunden" },
  "cacheStats.served": { en: "Served", sk: "Vydané", de: "Ausgeliefert" },
  "cacheStats.upstream": { en: "On cache.nixos.org", sk: "Na cache.nixos.org", de: "Auf cache.nixos.org" },
  "cacheStats.missing": { en: "Missing", sk: "Chýba", de: "Fehlt" },
  "cacheStats.error": { en: "GHCR did not answer", sk: "GHCR neodpovedal", de: "GHCR antwortete nicht" },
  "cacheStats.answered": { en: "Answered", sk: "Zodpovedané", de: "Beantwortet" },
  "cacheStats.failed": { en: "Failed", sk: "Zlyhané", de: "Fehlgeschlagen" },
  "cacheStats.refused": {
    en: "Refused, too many at once",
    sk: "Odmietnuté, priveľa naraz",
    de: "Abgelehnt, zu viele auf einmal",
  },
  "cacheStats.info": { en: "Cache details", sk: "Údaje o cache", de: "Angaben zum Cache" },
  "cacheStats.other": { en: "Other addresses", sk: "Iné adresy", de: "Andere Adressen" },
  "cacheStats.silent": {
    en: "The proxy did not answer. These numbers are from {time}.",
    sk: "Proxy neodpovedala. Tieto čísla sú z {time}.",
    de: "Der Proxy hat nicht geantwortet. Diese Zahlen sind von {time}.",
  },
  "cacheStats.never": {
    en: "The proxy did not answer.",
    sk: "Proxy neodpovedala.",
    de: "Der Proxy hat nicht geantwortet.",
  },
});
