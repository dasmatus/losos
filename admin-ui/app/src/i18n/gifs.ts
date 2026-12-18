import { defineMessages } from "./define";

/* GIFs in LosOS Chat (src/chat/gifs/): the GIPHY picker, the Tenor tab
 * and the GIFs in messages. "GIPHY" and "Tenor" are names, never
 * translated. */
export default defineMessages({
  "gifs.open": { en: "GIF", sk: "GIF", de: "GIF" },
  "gifs.picker": { en: "Pick a GIF", sk: "Vyberte GIF", de: "GIF auswählen" },
  "gifs.search": { en: "Search GIPHY", sk: "Hľadať na GIPHY", de: "Auf GIPHY suchen" },
  "gifs.loading": { en: "Loading GIFs", sk: "Načítavajú sa GIFy", de: "GIFs werden geladen" },
  "gifs.none": { en: "No GIFs for “{query}”", sk: "Žiadne GIFy pre „{query}“", de: "Keine GIFs für „{query}“" },
  "gifs.failed": { en: "GIPHY did not answer. Try again in a moment.", sk: "GIPHY neodpovedá. Skúste to o chvíľu znova.", de: "GIPHY antwortet nicht. Versuch es gleich noch einmal." },
  "gifs.more": { en: "More", sk: "Ďalšie", de: "Mehr" },
  "gifs.sendFailed": { en: "The GIF was not sent", sk: "GIF sa neodoslal", de: "Das GIF wurde nicht gesendet" },
  "gifs.poweredBy": { en: "Powered by GIPHY", sk: "Powered by GIPHY", de: "Powered by GIPHY" },
  "gifs.terms": { en: "GIPHY's terms", sk: "Podmienky GIPHY", de: "Bedingungen von GIPHY" },
  "gifs.terms.hint": {
    en: "Searching and every GIF go straight from your browser to GIPHY, so GIPHY sees your words and which GIFs you look at. GIPHY's User Terms, API Terms and Privacy Policy apply; click to open them.",
    sk: "Vyhľadávanie aj každý GIF idú priamo z vášho prehliadača do GIPHY, takže GIPHY vidí vaše slová a GIFy, ktoré si pozeráte. Platia podmienky používania, podmienky API a zásady ochrany súkromia GIPHY; kliknutím ich otvoríte.",
    de: "Die Suche und jedes GIF gehen direkt von deinem Browser zu GIPHY, also sieht GIPHY deine Wörter und welche GIFs du anschaust. Es gelten die Nutzungsbedingungen, die API-Bedingungen und die Datenschutzerklärung von GIPHY; klick, um sie zu öffnen.",
  },
  "gifs.terms.user": { en: "User Terms of Service", sk: "Podmienky používania", de: "Nutzungsbedingungen" },
  "gifs.terms.api": { en: "API Terms of Service", sk: "Podmienky API", de: "API-Bedingungen" },
  "gifs.terms.privacy": { en: "Privacy Policy", sk: "Zásady ochrany súkromia", de: "Datenschutzerklärung" },
  "gifs.tenor": { en: "Tenor", sk: "Tenor", de: "Tenor" },
  "gifs.tenor.open": { en: "Find one on Tenor", sk: "Nájsť na Tenore", de: "Auf Tenor suchen" },
  "gifs.tenor.hint": {
    en: "Tenor has no search for other apps any more. This opens Tenor in a new tab: copy a GIF's link there and paste it here. Tenor's own page shows it, with Google's and Facebook's trackers, and only in Chromium-based browsers.",
    sk: "Tenor už nemá vyhľadávanie pre iné aplikácie. Toto otvorí Tenor na novej karte: skopírujte tam odkaz na GIF a vložte ho sem. Zobrazí ho vlastná stránka Tenoru so sledovačmi Googlu a Facebooku, a len v prehliadačoch založených na Chromiu.",
    de: "Tenor hat keine Suche für andere Apps mehr. Das öffnet Tenor in einem neuen Tab: Kopier dort den Link eines GIFs und füg ihn hier ein. Tenors eigene Seite zeigt es, mit den Trackern von Google und Facebook, und nur in Chromium-basierten Browsern.",
  },
  "gifs.via": { en: "GIPHY", sk: "GIPHY", de: "GIPHY" },
  "gifs.by": { en: "GIPHY · {user}", sk: "GIPHY · {user}", de: "GIPHY · {user}" },
  "gifs.tenorFrame": { en: "Tenor GIF", sk: "GIF z Tenoru", de: "GIF von Tenor" },
});
