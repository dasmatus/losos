/* Whose law the confidentiality notice cites, read from the person's own
 * time zone: Slovak law in Slovakia, EU law elsewhere in the EEA, and wording
 * that names no statute anywhere else (Switzerland included). */

import type { Category } from "./grounds";

export enum Jurisdiction {
  Slovakia = "slovakia",
  Eea = "eea",
  Elsewhere = "elsewhere",
}

/** Picks the jurisdiction and the i18n keys the notice shows for it. */
export class LawOf {
  /** The jurisdiction of an IANA time zone such as "Europe/Bratislava". */
  static zone(zone: string): Jurisdiction {
    if (zone === "Europe/Bratislava") return Jurisdiction.Slovakia;
    return LawOf.inEea(zone) ? Jurisdiction.Eea : Jurisdiction.Elsewhere;
  }

  /** The jurisdiction of the browser this page runs in. */
  static here(): Jurisdiction {
    return LawOf.zone(Intl.DateTimeFormat().resolvedOptions().timeZone ?? "");
  }

  /** The zones of the EU's member states (outermost regions too), Iceland,
   * Liechtenstein and Norway. */
  static inEea(zone: string): boolean {
    const europe =
      /^Europe\/(Vienna|Brussels|Sofia|Zagreb|Nicosia|Prague|Copenhagen|Tallinn|Helsinki|Mariehamn|Paris|Berlin|Busingen|Athens|Budapest|Dublin|Rome|Riga|Vilnius|Luxembourg|Malta|Amsterdam|Warsaw|Lisbon|Bucharest|Ljubljana|Madrid|Stockholm|Oslo|Vaduz)$/;
    const beyond =
      /^(Atlantic\/(Madeira|Azores|Canary|Reykjavik|Jan_Mayen)|Africa\/Ceuta|Asia\/(Nicosia|Famagusta)|Arctic\/Longyearbyen|America\/(Guadeloupe|Martinique|Cayenne|Marigot)|Indian\/(Reunion|Mayotte))$/;
    return europe.test(zone) || beyond.test(zone);
  }

  /** The notice's title: a plain claim only where the law is named. */
  static titleKey(jurisdiction: Jurisdiction): string {
    return jurisdiction === Jurisdiction.Elsewhere
      ? "superDuperSecureMessaging.lawTitleElsewhere"
      : "superDuperSecureMessaging.lawTitle";
  }

  /** The reason under the title. Beliefs and insider dealing already cite EU
   * law alone, so the EEA shares Slovakia's text for those two. */
  static reasonKey(category: Category, jurisdiction: Jurisdiction): string {
    if (jurisdiction === Jurisdiction.Elsewhere) return `superDuperSecureMessaging.reasonElsewhere.${category}`;
    const euOnly = category === "beliefs" || category === "insider";
    if (jurisdiction === Jurisdiction.Eea && !euOnly) return `superDuperSecureMessaging.reasonEea.${category}`;
    return `superDuperSecureMessaging.reason.${category}`;
  }
}
