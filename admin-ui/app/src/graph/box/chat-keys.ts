/* Made by scripts/graph.ts from backend/graphql/chat-keys.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { ChatKeys, ChatKeysInput, Deleted } from "./chat-keys-types";

/** The person's sealed chat keys, opened only by their passkey. */
export function chatKeys<T = ChatKeys>(options: AskOptions = {}): Promise<T> {
  return box.ask("chatKeys", "query chatKeys { chatKeys { seals { version rpId credentialId salt iv ciphertext } } }", {}, options);
}

/** Keeps a sealed copy of the person's chat keys. */
export function chatKeysSave<T = ChatKeys>(given: { input: ChatKeysInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("chatKeysSave", "mutation chatKeysSave($input: ChatKeysInput!) { chatKeysSave(input: $input) { seals { version rpId credentialId salt iv ciphertext } } }", given, options);
}

/** Drops the person's sealed chat keys. */
export function chatKeysForget<T = Deleted>(options: AskOptions = {}): Promise<T> {
  return box.ask("chatKeysForget", "mutation chatKeysForget { chatKeysForget { deleted } }", {}, options);
}
