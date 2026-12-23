import * as React from "react";
import type { MatrixClient } from "matrix-js-sdk";
import { Play } from "@keyline-icons/react";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { fileNameOf, formatSize, infoOf, sourceOf } from "./media-content";
import { useMedia } from "./use-media";

/* A video or a sound in a message. A short one is fetched with the
 * conversation. A larger one, or one whose sender did not say how large it
 * is, waits for a press: anyone in the room can post a few of them, and
 * showing the room must not download them all. */

enum Unasked {
  /** The most bytes fetched before anybody pressed anything. */
  MaxBytes = 4_194_304,
}

export function Playable({ client, content, video }: { client: MatrixClient; content: Record<string, unknown>; video: boolean }) {
  const t = useT();
  const [asked, setAsked] = React.useState(false);
  const { mimetype, size } = infoOf(content);
  const small = size !== undefined && size <= Unasked.MaxBytes;
  const source = asked || small ? sourceOf(content) : null;
  const { url, failed, tooBig } = useMedia(client, source, mimetype, asked ? {} : { atMost: Unasked.MaxBytes });
  if (failed) return <p className="text-[13px] text-muted">{t("chat.media.failed")}</p>;
  if (source === null || tooBig) {
    const name = fileNameOf(content);
    // A size that turned out wrong is not repeated.
    return <Waiting name={name} detail={small || size === undefined ? mimetype : formatSize(size)} onPlay={() => setAsked(true)} />;
  }
  if (url === null) return <span className="block h-10 w-64 animate-breathe rounded-control bg-sunk" />;
  return video ? (
    <video src={url} controls autoPlay={asked} preload="metadata" className="max-h-96 max-w-full rounded-control border border-hair sm:max-w-sm" />
  ) : (
    <audio src={url} controls autoPlay={asked} preload="metadata" className="w-72 max-w-full" />
  );
}

/* Looks like the card of any other file, with Play where that has Download. */
function Waiting({ name, detail, onPlay }: { name: string; detail: string; onPlay: () => void }) {
  const t = useT();
  return (
    <button
      type="button"
      data-media-waiting
      aria-label={t("chat.media.play", { name, size: detail })}
      onClick={onPlay}
      className="flex w-72 max-w-full items-center gap-3 rounded-control border border-line bg-surface px-3 py-2 text-left hover:bg-sunk"
    >
      <KeylineIcon icon={Play} className="size-5 text-muted" />
      <span className="min-w-0 flex-1">
        <span className="block truncate text-[13.5px] font-medium">{name}</span>
        <span className="block text-[12px] text-muted">{detail}</span>
      </span>
    </button>
  );
}
