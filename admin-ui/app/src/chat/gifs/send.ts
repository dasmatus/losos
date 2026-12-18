/* Sending a GIF picked from GIPHY: a text message whose body is the GIF's
 * page on GIPHY, which every Matrix app can show, and `org.losos.gif`,
 * from which LosOS Chat draws the picture (message.tsx). Nothing is
 * uploaded: GIPHY's terms forbid keeping a copy of its pictures. */

import type { MatrixClient } from "matrix-js-sdk";
import { sendContent } from "../model";
import { giphyPage, type GifContent, type GiphyGif } from "./giphy";

/** The message for a GIF, in a thread or a reply when `relation` says so. */
export function gifMessage(gif: GiphyGif, relation: Record<string, unknown> | null): Record<string, unknown> {
  const carried: GifContent = { provider: "giphy", id: gif.id, title: gif.title, user: gif.user, w: gif.width, h: gif.height };
  return {
    msgtype: "m.text",
    body: giphyPage(gif.id),
    "org.losos.gif": carried,
    "m.mentions": {},
    ...(relation === null ? {} : { "m.relates_to": relation }),
  };
}

export function sendGif(client: MatrixClient, roomId: string, gif: GiphyGif, relation: Record<string, unknown> | null): Promise<unknown> {
  return sendContent(client, roomId, gifMessage(gif, relation));
}
