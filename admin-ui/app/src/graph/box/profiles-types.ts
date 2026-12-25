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
  /** Their role. */
  role: string;
  roleName: string | null;
  page: ProfilePage;
}

export interface AccountProfileUpdateInput {
  /** At most 40 characters. They stay when left out. */
  pronouns?: string | null;
  /** One line, at most 160 characters. It stays when left out. */
  about?: string | null;
  /** teal, blue, violet, rose, amber or green. Null goes back to the colour the name gives; left out, it stays. */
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
  /** Their role. */
  role: string;
  roleName: string | null;
  page: ProfilePage;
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
  /** Replaces both the title and the body. */
  words?: OwnWordsInput | null;
  /** The parts the page shows: accolades, words, forum and repos, top to bottom; one left out is hidden. */
  showcases?: string[] | null;
}

export interface AccoladeInput {
  /** One emoji, drawn as its medal. */
  emblem: string;
  title: string;
  /** Empty when left out. */
  note?: string | null;
}

export interface OwnWordsInput {
  /** Emptied when left out. */
  title?: string | null;
  /** Plain text. Emptied when left out. */
  body?: string | null;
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
  /** picture, banner or accolades. accolades also empties their own words and resets the showcases. */
  kind: string;
}
