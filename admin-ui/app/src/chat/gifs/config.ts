/* Whether this box lets chat show GIFs, and from where: GET /api/chat's
 * `gifs` (backend/src/chat_gifs.rs, set by modules/chat-gifs.nix). Asked
 * once per page; every message and the composer read the same answer. */

import * as React from "react";

export interface GiphySettings {
  key: string;
  rating: "g" | "pg" | "pg-13" | "r";
}

export interface ChatGifs {
  giphy: GiphySettings | null;
  tenor: boolean;
}

function none(): ChatGifs {
  return { giphy: null, tenor: false };
}

let asked: Promise<ChatGifs> | null = null;

/** The box's GIF settings; none when chat cannot say. */
export function chatGifs(): Promise<ChatGifs> {
  asked ??= fetch("/api/chat", { cache: "no-store", credentials: "same-origin" })
    .then(async (response) => (response.ok ? ((await response.json()) as { gifs?: ChatGifs }).gifs ?? none() : none()))
    .catch(() => none());
  return asked;
}

/** The same, for a component: none until the answer arrives. */
export function useChatGifs(): ChatGifs {
  const [gifs, setGifs] = React.useState<ChatGifs>(none);
  React.useEffect(() => {
    let live = true;
    void chatGifs().then((answer) => {
      if (live) setGifs(answer);
    });
    return () => {
      live = false;
    };
  }, []);
  return gifs;
}
