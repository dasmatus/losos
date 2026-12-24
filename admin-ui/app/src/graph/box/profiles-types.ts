/* Made by scripts/graph.ts from backend/graphql/profiles.graphql: change that. */

export interface Profile {
  name: string;
  displayName: string;
  pronouns: string;
  about: string;
  accent: string;
  /** False while the colour is the one their name gives them. */
  accentChosen: boolean;
  /** `/api/profiles/<name>/picture?v=N`, or null. */
  picture: string | null;
  /** `/api/profiles/<name>/banner?v=N`, or null. */
  banner: string | null;
  /** Their role; missing on an older lososd. */
  role: string | null;
  roleName: string | null;
}

export interface AccountProfileUpdateInput {
  pronouns?: string | null;
  about?: string | null;
  accent?: string | null;
}

export interface PagedProfile {
  name: string;
  displayName: string;
  pronouns: string;
  about: string;
  accent: string;
  /** False while the colour is the one their name gives them. */
  accentChosen: boolean;
  /** `/api/profiles/<name>/picture?v=N`, or null. */
  picture: string | null;
  /** `/api/profiles/<name>/banner?v=N`, or null. */
  banner: string | null;
  /** Their role; missing on an older lososd. */
  role: string | null;
  roleName: string | null;
  page: ProfilePage | null;
}

export interface ProfilePage {
  accolades: Accolade[];
  words: OwnWords;
  /** The parts the page shows, top to bottom; one left out is hidden. */
  showcases: string[];
}

export interface Accolade {
  /** One emoji, drawn as its medal. */
  emblem: string;
  title: string;
  note: string;
}

export interface OwnWords {
  title: string;
  body: string;
}

export interface AccountPageInput {
  accolades?: AccoladeInput[] | null;
  words?: OwnWordsInput | null;
  /** The parts the page shows, top to bottom; one left out is hidden. */
  showcases?: string[] | null;
}

export interface AccoladeInput {
  /** One emoji, drawn as its medal. */
  emblem: string;
  title: string;
  note: string;
}

export interface OwnWordsInput {
  title: string;
  body: string;
}

export interface Profiles {
  people: Profile[];
}

export interface PersonProfileClear {
  name: string;
  kind: string;
  cleared: boolean;
}

export interface PersonProfileClearInput {
  name: string;
  kind: string;
}
