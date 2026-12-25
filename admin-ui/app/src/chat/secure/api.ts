/* Super duper secure messaging mode: the box's routes for one person's own
 * SimpleX profile (backend/src/http/super_duper_secure.rs). */

import * as React from "react";
import { sdsmmChats, sdsmmConnect, sdsmmGroup, sdsmmInvite, sdsmmMessages, sdsmmSend, sdsmmStatus } from "@/graph/box/secure-chat";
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

export function useSuperDuperSecure(): { suggestions: boolean } | null {
  const [state, setState] = React.useState<{ suggestions: boolean } | null>(null);
  React.useEffect(() => {
    let live = true;
    superDuperSecureApi
      .status()
      .then((answer) => {
        if (!live) return;
        if (answer.on === false || answer.off === true) setState(null);
        else setState({ suggestions: answer.suggestions === true });
      })
      .catch(() => {
        if (live) setState(null);
      });
    return () => {
      live = false;
    };
  }, []);
  return state;
}
