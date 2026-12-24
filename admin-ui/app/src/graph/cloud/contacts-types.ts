/* Made by scripts/graph.ts from backend/graphql-cloud/contacts.graphql: change that. */

export interface Contacts {
  contacts: Contact[];
}

export interface Contact {
  id: string;
  name: string;
  n: ContactName | null;
  nickname: string | null;
  org: string | null;
  title: string | null;
  emails: ContactLabelled[] | null;
  phones: ContactLabelled[] | null;
  addresses: ContactAddress[] | null;
  urls: ContactLabelled[] | null;
  tags: string[] | null;
  /** `YYYY-MM-DD`, or `--MM-DD` without the year. */
  birthday: string | null;
  note: string | null;
  /** A Matrix user ID, `@name:server`. */
  matrix: string | null;
  /** A mesh address, `name@box`. */
  mesh: string | null;
  uid: string | null;
  /** The address book it is in, by name. */
  book: string;
  /** Where the photo loads from. */
  photo: string | null;
  /** Unix milliseconds. */
  updated: number;
}

export interface ContactName {
  family: string;
  given: string;
  additional: string;
  prefix: string;
  suffix: string;
}

export interface ContactLabelled {
  value: string;
  /** `home`, `work`, `mobile`, `fax`, `other` or a word of the person's own. */
  label: string;
}

export interface ContactAddress {
  street: string;
  locality: string;
  region: string;
  code: string;
  country: string;
  label: string;
}

export interface ContactRemoved {
  /** The contact's id. */
  removed: string;
}

export interface ContactMatches {
  matches: ContactMatch[];
  /** Every Matrix ID in the book. */
  knownMatrixIds: string[];
}

export interface ContactMatch {
  /** Lower fits better. */
  rank: number;
  key: string;
  source: string;
  name: string;
  picture: string | null;
  emails: string[];
  matrixId: string | null;
  meshAddress: string | null;
  contactId: string | null;
}

export interface ContactInput {
  name: string;
  n?: ContactNameInput | null;
  nickname?: string | null;
  org?: string | null;
  title?: string | null;
  emails?: ContactLabelledInput[] | null;
  phones?: ContactLabelledInput[] | null;
  addresses?: ContactAddressInput[] | null;
  urls?: ContactLabelledInput[] | null;
  tags?: string[] | null;
  birthday?: string | null;
  note?: string | null;
  matrix?: string | null;
  mesh?: string | null;
  uid?: string | null;
}

export interface ContactNameInput {
  family?: string | null;
  given?: string | null;
  additional?: string | null;
  prefix?: string | null;
  suffix?: string | null;
}

export interface ContactLabelledInput {
  value: string;
  label?: string | null;
}

export interface ContactAddressInput {
  street?: string | null;
  locality?: string | null;
  region?: string | null;
  code?: string | null;
  country?: string | null;
  label?: string | null;
}

export interface ContactTagsInput {
  tags: string[];
}
