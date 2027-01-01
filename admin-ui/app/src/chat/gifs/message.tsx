/* A text message that is a GIF. A GIF sent from the GIPHY tab carries
 * `org.losos.gif` beside a link to its GIPHY page (the body other Matrix
 * apps show); a pasted Tenor link is a GIF by its address alone. Each is
 * drawn only while the box has that source on (config.ts) and, for
 * Tenor, where the browser can frame it; otherwise it stays the link it
 * is. The picture comes from GIPHY's own host, by the GIF's id, never
 * from an address in the message: GIPHY's terms forbid copies on the box. */

import { useT } from "@/lib/i18n-react";
import { boxNames } from "../model";
import { MarkdownText } from "../markdown-body";
import { useChatGifs } from "./config";
import { gifOf, giphyPicture, type GifContent } from "./giphy";
import { tenorEmbed, tenorFramable, tenorIdOf } from "./tenor";

function GiphyPicture({ gif }: { gif: GifContent }) {
  const t = useT();
  const height = Math.min(200, gif.h);
  const width = Math.round((gif.w / gif.h) * height);
  return (
    <figure data-slot="chat-gif" data-gif-provider="giphy" className="flex w-fit max-w-full flex-col gap-0.5">
      <img src={giphyPicture(gif.id)} alt={gif.title} width={width} height={height} loading="lazy" crossOrigin="anonymous" referrerPolicy="no-referrer" className="h-auto max-w-full rounded-card bg-sunk" />
      <figcaption className="text-[11.5px] text-ink">{gif.user === "" ? t("gifs.via") : t("gifs.by", { user: gif.user })}</figcaption>
    </figure>
  );
}

function TenorFrame({ id }: { id: string }) {
  const t = useT();
  return (
    <iframe
      // A boolean attribute to React, which drops an empty string, and
      // not in React's types yet. Set before the frame is in the page.
      {...({ credentialless: true } as Record<string, boolean>)}
      src={tenorEmbed(id)}
      title={t("gifs.tenorFrame")}
      sandbox="allow-scripts allow-popups allow-popups-to-escape-sandbox"
      referrerPolicy="no-referrer"
      loading="lazy"
      data-slot="chat-gif"
      data-gif-provider="tenor"
      className="aspect-[4/3] w-[280px] max-w-full rounded-card border-0 bg-sunk"
    />
  );
}

export function GifOrText({ content, text, me }: { content: Record<string, unknown>; text: string; me: string }) {
  const gifs = useChatGifs();
  const giphy = gifOf(content);
  if (giphy !== null && gifs.giphy !== null) return <GiphyPicture gif={giphy} />;
  const tenor = tenorIdOf(text);
  if (tenor !== null && gifs.tenor && tenorFramable()) return <TenorFrame id={tenor} />;
  return <MarkdownText text={text} me={me} names={boxNames} />;
}
