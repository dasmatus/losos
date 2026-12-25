/* A contact in LosOS Contacts (backend/graphql-cloud/contacts.graphql). A
 * field the card does not have is left out. */

export interface ContactLabelled {
  value: string;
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

export interface ContactName {
  family: string;
  given: string;
  additional: string;
  prefix: string;
  suffix: string;
}

/** A contact's fields, as the page sends them to be saved. */
export interface ContactFields {
  name: string;
  n?: ContactName;
  nickname?: string;
  org?: string;
  title?: string;
  emails?: ContactLabelled[];
  phones?: ContactLabelled[];
  addresses?: ContactAddress[];
  urls?: ContactLabelled[];
  /** The person's own words for this contact, like "Family" or "Work".
   *  Kept in the card's `CATEGORIES`, so a phone sees them too. */
  tags?: string[];
  /** `YYYY-MM-DD`, or `--MM-DD` without the year. */
  birthday?: string;
  note?: string;
  /** A Matrix user ID, `@name:server`. */
  matrix?: string;
  /** A mesh address, `name@box`, for sharing files. */
  mesh?: string;
  uid?: string;
}

/** A contact as the book keeps it. */
export interface Contact extends ContactFields {
  id: string;
  /** The address book it is in, by name. */
  book?: string;
  /** Where the photo loads from, versioned; absent without one. */
  photo?: string;
  updated: number;
}

export interface ContactsImport {
  added: number;
  updated: number;
  skipped: number;
  photosDropped: number;
  leftOut: number;
}
