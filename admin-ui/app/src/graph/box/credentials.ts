/* Made by scripts/graph.ts from backend/graphql/credentials.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { CredentialRotate, Credentials } from "./credentials-types";

/** Every credential the box keeps, without any value. */
export function credentialsList<T = Credentials>(options: AskOptions = {}): Promise<T> {
  return box.ask("credentialsList", "query credentialsList { credentialsList { key credentials { name app description source set updated sealedWith services rotate pane remade adopted } } }", {}, options);
}

/** Make a new value for a credential the box makes itself, and restart what reads it. The value is never shown. */
export function credentialRotate<T = CredentialRotate>(given: { name: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("credentialRotate", "mutation credentialRotate($name: String!) { credentialRotate(name: $name) { credential { name app description source set updated sealedWith services rotate pane remade adopted } } }", given, options);
}
