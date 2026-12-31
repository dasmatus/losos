/* The people a picker offers, from lososd (backend/src/contacts.rs). */

import { contactsSuggest } from "@/graph/box/search";
import { ApiError, type RequestOptions } from "./api";

/** One person a picker offers: a contact, or someone on this box or on a
 *  box paired with it. */
export interface ContactSuggestion {
  key: string;
  source: "contact" | "box" | "mesh";
  name: string;
  picture?: string | null;
  emails: string[];
  matrixId?: string | null;
  meshAddress?: string | null;
  contactId?: string | null;
  /** Their account in this box's LosOS Repos. */
  account?: string | null;
  /** The box they are on, when it is another one. */
  boxName?: string | null;
}

/** GET /api/contacts/suggest, the people a picker offers for `q`: the
 *  caller's contacts and the people on this box. Empty for the spare key. */
export async function suggestContacts(
  q: string,
  want: "any" | "email" | "matrix" | "mesh" | "box" | "repos" = "any",
  { limit = 8, ...options }: RequestOptions & { limit?: number } = {},
): Promise<ContactSuggestion[]> {
  try {
    const answer = await contactsSuggest<{ contacts?: ContactSuggestion[] | null }>({ q, want, limit }, options);
    return answer.contacts ?? [];
  } catch (error) {
    if (error instanceof ApiError && (error.status === 404 || error.status === 403)) return [];
    throw error;
  }
}
