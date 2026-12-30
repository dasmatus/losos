/* Super duper secure messaging mode: the box's routes for one person's own
 * SimpleX profile (backend/src/http/super_duper_secure.rs). */

import { sdsmmChats, sdsmmConnect, sdsmmGroup, sdsmmInvite, sdsmmMessages, sdsmmSend, sdsmmStatus } from "@/graph/box/secure-chat";
import { useKeptAside } from "@/kept/use-kept";
import { ApiError } from "@/lib/api";

export type SuperDuperKind = "contact" | "group";

export interface SuperDuperRef {
  kind: SuperDuperKind;
  id: number;
}

export type SuperDuperChat = {
  kind: SuperDuperKind;
  id: number;
  name: string;
  ready: boolean;
};

export type SuperDuperMessage = {
  id: number;
  at: string;
  mine: boolean;
  text: string;
  from: string;
};

export type SuperDuperInvitation = {
  kind: "invitation";
  link: string;
};

export type SuperDuperSwitched = SuperDuperRef | SuperDuperInvitation;

export type SuperDuperRoute =
  | { type: "conversation"; kind: SuperDuperKind; id: number }
  | { type: "join"; link: string }
  | null;

export class SuperDuperError extends Error {
  readonly #status: number;
  get status() { return this.#status; }
  constructor(status: number, message: string) {
    super(message);
    this.#status = status;
  }
}

/** What the box answers, as the person signed in through LosOS Login. */
async function asked<T>(answer: Promise<T>): Promise<T> {
  try {
    return await answer;
  } catch (error) {
    throw error instanceof ApiError ? new SuperDuperError(error.status, error.message) : error;
  }
}

export const superDuperSecureApi = {
  status(): Promise<{ on?: boolean | null; off?: boolean | null; suggestions?: boolean | null; model?: boolean | null }> {
    return asked(sdsmmStatus({ anonymous: true }));
  },
  async chats(): Promise<SuperDuperChat[]> {
    return (await asked(sdsmmChats<{ chats?: SuperDuperChat[] }>({ anonymous: true }))).chats ?? [];
  },
  invite(): Promise<{ link: string; id?: number | null }> {
    return asked(sdsmmInvite({ anonymous: true }));
  },
  connect(link: string): Promise<{ ok: true }> {
    return asked(sdsmmConnect({ input: { link } }, { anonymous: true }));
  },
  group(name: string): Promise<{ id: number; link: string }> {
    return asked(sdsmmGroup({ input: { name } }, { anonymous: true }));
  },
  async messages(kind: SuperDuperKind, id: number, after: number | null = null): Promise<SuperDuperMessage[]> {
    const answer = await asked(sdsmmMessages<{ messages?: SuperDuperMessage[] }>({ kind, id, after }, { anonymous: true }));
    return answer.messages ?? [];
  },
  async send(kind: SuperDuperKind, id: number, text: string): Promise<SuperDuperMessage | null> {
    const input = { kind, id, text };
    return (await asked(sdsmmSend<{ message?: SuperDuperMessage | null }>({ input }, { anonymous: true }))).message ?? null;
  },
};

type Suggesting = { suggestions: boolean } | null;

async function suggesting(): Promise<Suggesting> {
  const answer = await superDuperSecureApi.status();
  return answer.on === false || answer.off === true ? null : { suggestions: answer.suggestions === true };
}

/** Whether SDSMM is on, and suggests itself. One answer for the whole page: a
 *  room or thread opened later has it at once, so the message box of a
 *  switched conversation never shows for a moment. */
export function useSuperDuperSecure(): Suggesting {
  return useKeptAside("chat/sdsmm", suggesting).value ?? null;
}
