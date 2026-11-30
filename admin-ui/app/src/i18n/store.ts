import { defineMessages } from "./define";

/* Shared keys for the app-store sections on the Apps pane (src/store/).
 * Keys are namespaced `store.…`; each section's own strings live in its
 * own module (store-mcps, store-services, store-skills, store-sharing).
 * Nothing names a container runtime, an orchestrator or any of their nouns.
 */
export default defineMessages({
  "store.title": { en: "App store", sk: "Obchod s aplikáciami", de: "App-Store" },

  /* The explicit scope marker shown on every section. */
  "store.scope.system": { en: "System", sk: "Systém", de: "System" },
  "store.scope.user": { en: "User", sk: "Používateľ", de: "Benutzer" },

  /* The category/scope switcher (src/store/category-switcher.tsx). */
  "store.categorySwitcher.label": {
    en: "Store category",
    sk: "Kategória obchodu",
    de: "Store-Kategorie",
  },
});
