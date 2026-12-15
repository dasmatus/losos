/* Super duper secure messaging mode: the box's routes for one person's own
 * SimpleX profile (backend/src/http/super_duper_secure.rs). */

import * as React from "react";


/** Where lososd serves the mode. */
export enum SecureApi {
  Base = "/api/chat/super-duper-secure",
}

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
  readonly status: number;
  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

async function superDuperRequest<T>(path: string, init: RequestInit = {}): Promise<T> {
  const headers = new Headers(init.headers);
  if (init.body !== undefined && !headers.has("Content-Type")) headers.set("Content-Type", "application/json");
  const response = await fetch(`${SecureApi.Base}${path}`, {
    cache: "no-store",
    credentials: "same-origin",
    ...init,
    headers,
  });
  if (!response.ok) {
    let message = `${response.status}`;
    try {
      const body = (await response.json()) as { error?: unknown };
      if (typeof body.error === "string") message = body.error;
    } catch {
    }
    throw new SuperDuperError(response.status, message);
  }
  return (await response.json()) as T;
}

function superDuperPost<T>(path: string, body: Record<string, unknown>): Promise<T> {
  return superDuperRequest<T>(path, { method: "POST", body: JSON.stringify(body) });
}

export const superDuperSecureApi = {
  status(): Promise<{ on?: boolean; off?: boolean; suggestions?: boolean; model?: boolean }> {
    return superDuperRequest<{ on?: boolean; off?: boolean; suggestions?: boolean; model?: boolean }>("");
  },
  chats(): Promise<SuperDuperChat[]> {
    return superDuperRequest<{ chats: SuperDuperChat[] }>("/chats").then((answer) => answer.chats ?? []);
  },
  invite(): Promise<{ link: string; id?: number }> {
    return superDuperPost<{ link: string; id?: number }>("/invite", {});
  },
  connect(link: string): Promise<{ ok: true }> {
    return superDuperPost<{ ok: true }>("/connect", { link });
  },
  group(name: string): Promise<{ id: number; link: string }> {
    return superDuperPost<{ id: number; link: string }>("/group", { name });
  },
  messages(kind: SuperDuperKind, id: number, after: number | null = null): Promise<SuperDuperMessage[]> {
    const params = new URLSearchParams({ kind, id: String(id) });
    if (after !== null) params.set("after", String(after));
    return superDuperRequest<{ messages: SuperDuperMessage[] }>(`/messages?${params.toString()}`).then((answer) => answer.messages ?? []);
  },
  send(kind: SuperDuperKind, id: number, text: string): Promise<SuperDuperMessage | null> {
    return superDuperPost<{ message?: SuperDuperMessage }>("/send", { kind, id, text }).then((answer) => answer.message ?? null);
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
