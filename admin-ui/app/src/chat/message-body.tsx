import * as React from "react";
import { EventType, type MatrixClient, type MatrixEvent } from "matrix-js-sdk";
import { Masked } from "@/components/details";
import { HiddenPicture, NudityGuard } from "@/components/hidden-picture";
import {
  CodeBlock,
  CodeBlockActions,
  CodeBlockContent,
  CodeBlockCopyButton,
  CodeBlockHeader,
  CodeBlockLine,
  CodeBlockTitle,
} from "@/components/ui/code-block";
import { Trace, TraceCollapsible, TraceCollapsibleContent, TraceCollapsibleTrigger, TraceDescription, TraceIcon, TraceLine, TraceTitle } from "@/components/ui/trace";
import { useHighlightedCode } from "@/hooks/use-highlighted-code";
import { valid as validBlurHash } from "@/lib/blurhash";
import { useT } from "@/lib/i18n-react";
import { trustSender, useRevealed, useSenderShown } from "@/lib/pictures";
import { openFileHref } from "@/lib/intents";
import { cn } from "@/lib/utils";
import { saveAttachment, useCloud, useSaved } from "./cloud";
import { OfficeComment } from "./office-comment";
import { download } from "./media";
import { fileNameOf, formatSize, infoOf, sourceOf } from "./media-content";
import { OFFICE_COMMENT_EVENT } from "./model";
import { MentionChip } from "@/components/mention-chip";
import { mentionSegments } from "@/lib/mentions";
import { MarkdownText } from "./markdown-body";
import { GifOrText } from "./gifs/message";
import { Playable } from "./playable";
import { useMedia } from "./use-media";
import { KeylineIcon } from "@/lib/icon";
import { Brain, CloudCheck, CloudUpload, Download, File, Lock, Wrench } from "@keyline-icons/react";

export { carriesFile, fileNameOf, infoOf, sourceOf } from "./media-content";

/* A message's body. Only the plain `body` is drawn, never `formatted_body`:
 * HTML from other servers would need a sanitiser, and the plain text is
 * always there. Links, Matrix IDs and in-app @ mentions are picked out of
 * it, and card and ID numbers are drawn black (components/details.tsx). */

const URL = /https?:\/\/[^\s<>"']+[^\s<>"'.,;:!?)\]]/gi;

export function RichText({ text, me, names }: { text: string; me: string; names?: ReadonlyMap<string, string> }) {
  const parts: React.ReactNode[] = [];
  const segments = mentionSegments(text);
  let n = 0;
  for (const seg of segments) {
    if (seg.kind === "chip") {
      const mention =
        seg.mention.kind === "person" && seg.mention.matrixId !== undefined && names !== undefined
          ? { ...seg.mention, label: names.get(seg.mention.matrixId) ?? seg.mention.label, person: { ...seg.mention.person, displayName: names.get(seg.mention.matrixId) ?? seg.mention.label } }
          : seg.mention;
      const mine = mention.kind === "person" && mention.matrixId === me;
      parts.push(
        <MentionChip
          key={`m${n++}`}
          mention={mention}
          className={mine ? "bg-accent text-surface" : undefined}
        />,
      );
      continue;
    }
    let last = 0;
    for (const match of seg.text.matchAll(URL)) {
      const at = match.index;
      if (at > last) parts.push(<Masked key={`t${n}-${last}`} text={seg.text.slice(last, at)} />);
      parts.push(
        <a key={`u${n}-${at}`} href={match[0]} target="_blank" rel="noreferrer noopener" className="text-accent underline underline-offset-2 break-all">
          {match[0]}
        </a>,
      );
      last = at + match[0].length;
    }
    if (last < seg.text.length) parts.push(<Masked key={`t${n}-${last}`} text={seg.text.slice(last)} />);
    n += 1;
  }
  return <>{parts}</>;
}

/* A tool call that the agent has already finished. The Matrix field is
 * additive: an old event has no field at all, and a malformed one yields no
 * rows. Nothing here invents a running, pending or failed step. */
interface CompletedToolCall {
  id: string;
  name: string;
  arguments: string;
}

function toolCallsOf(content: Record<string, unknown>): CompletedToolCall[] {
  const raw = content["org.losos.tool_calls"];
  if (!Array.isArray(raw)) return [];
  const out: CompletedToolCall[] = [];
  for (const item of raw) {
    if (typeof item !== "object" || item === null) continue;
    const call = item as Record<string, unknown>;
    if (typeof call.name !== "string" || call.name.trim() === "" || typeof call.arguments !== "string") continue;
    out.push({
      id: typeof call.id === "string" ? call.id : "",
      name: call.name,
      arguments: call.arguments,
    });
  }
  return out;
}

/** The BlurHash a picture's sender put in its `info` (MSC2448), if any. */
export function blurHashOf(content: Record<string, unknown>): string | null {
  const info = (typeof content["info"] === "object" && content["info"] !== null ? content["info"] : {}) as Record<string, unknown>;
  const hash = info["xyz.amorgan.blurhash"] ?? info["blurhash"];
  return validBlurHash(hash) ? hash : null;
}

/* A picture from someone else waits blurred until it is pressed, unless the
 * person's settings show this sender's pictures at once (lib/pictures.ts).
 * Until then nothing of it is fetched: the placeholder is drawn from the
 * BlurHash in the (already decrypted) event. */
function Picture({
  client,
  event,
  content,
  me,
  onOpen,
}: {
  client: MatrixClient;
  event: MatrixEvent;
  content: Record<string, unknown>;
  me: string;
  onOpen: (url: string) => void;
}) {
  const sender = event.getSender() ?? "";
  const mine = sender === me;
  const answer = useSenderShown(mine ? null : sender);
  const [revealed, reveal] = useRevealed(event.getId() ?? sourceOf(content).file?.url ?? sourceOf(content).url ?? "");
  const info = infoOf(content);
  if (!mine && !revealed && answer?.shown !== true) {
    if (answer === null) return <span className="block h-44 w-72 max-w-full animate-breathe rounded-control bg-sunk" />;
    const name = event.sender?.name ?? sender;
    const ratio = info.w !== undefined && info.h !== undefined && info.w > 0 ? info.h / info.w : undefined;
    return (
      <HiddenPicture
        from={name}
        hash={blurHashOf(content)}
        {...(ratio !== undefined ? { ratio } : {})}
        onReveal={reveal}
        onTrust={() => void trustSender(sender).catch(reveal)}
      />
    );
  }
  return <ShownPicture client={client} content={content} onOpen={onOpen} />;
}

function ShownPicture({ client, content, onOpen }: { client: MatrixClient; content: Record<string, unknown>; onOpen: (url: string) => void }) {
  const t = useT();
  const info = infoOf(content);
  const { url, failed } = useMedia(client, sourceOf(content), info.mimetype, { thumb: 640 });
  const ratio = info.w !== undefined && info.h !== undefined && info.w > 0 ? Math.min(info.h / info.w, 1.5) : 0.66;
  if (failed) return <p className="text-[13px] text-muted">{t("chat.media.failed")}</p>;
  return (
    <NudityGuard src={url}>
      <button
        type="button"
        onClick={() => url !== null && onOpen(url)}
        className="block overflow-hidden rounded-control border border-hair bg-sunk"
        aria-label={t("chat.media.open")}
      >
        {url === null ? (
          <span className={cn("block w-72 max-w-full animate-breathe bg-sunk", ratio > 1 ? "h-96" : ratio > 0.8 ? "h-64" : "h-44")} />
        ) : (
          <img src={url} alt={typeof content["body"] === "string" ? content["body"] : ""} className="block max-h-96 max-w-full object-contain sm:max-w-sm" />
        )}
      </button>
    </NudityGuard>
  );
}

function FileCard({ client, event, content }: { client: MatrixClient; event: MatrixEvent; content: Record<string, unknown> }) {
  const t = useT();
  const info = infoOf(content);
  const name = fileNameOf(content);
  const cloud = useCloud();
  const eventId = event.getId() ?? "";
  const kept = useSaved(eventId);
  const [busy, setBusy] = React.useState(false);
  const [failed, setFailed] = React.useState(false);
  return (
    <div className="flex w-72 max-w-full items-center gap-3 rounded-control border border-line bg-surface px-3 py-2">
      <KeylineIcon icon={File} className="size-5 text-muted" />
      <div className="min-w-0 flex-1">
        <p className="truncate text-[13.5px] font-medium">{name}</p>
        <p className="text-[12px] text-muted">{failed ? t("chat.media.failed") : info.size !== undefined ? formatSize(info.size) : info.mimetype}</p>
      </div>
      <button
        type="button"
        disabled={busy}
        aria-label={t("chat.media.download", { name })}
        className="rounded-control p-1.5 text-muted hover:bg-sunk hover:text-ink disabled:opacity-45"
        onClick={() => {
          setBusy(true);
          setFailed(false);
          download(client, sourceOf(content), info.mimetype, name)
            .catch(() => setFailed(true))
            .finally(() => setBusy(false));
        }}
      >
        <KeylineIcon icon={Download} className="size-4" />
      </button>
      {cloud && kept !== undefined && (
        <a
          href={openFileHref(kept.id)}
          aria-label={t("chat.media.openSaved", { name })}
          title={t("chat.media.openSaved", { name })}
          className="rounded-control p-1.5 text-accent hover:bg-sunk"
        >
          <KeylineIcon icon={CloudCheck} className="size-4" />
        </a>
      )}
      {cloud && kept === undefined && (
        <button
          type="button"
          aria-label={t("chat.media.save", { name })}
          title={t("chat.media.save", { name })}
          className="rounded-control p-1.5 text-muted hover:bg-sunk hover:text-ink"
          onClick={() => void saveAttachment(client, t, { eventId, source: sourceOf(content), mime: info.mimetype, name })}
        >
          <KeylineIcon icon={CloudUpload} className="size-4" />
        </button>
      )}
    </div>
  );
}

/* The model's reasoning, in the same Trace group as its tool calls. The
 * title says what the row is; the icon is decorative (TraceIcon hides it). */
function ThinkingTrace({ thinking }: { thinking: string }) {
  const t = useT();
  return (
    <TraceCollapsible>
      <TraceCollapsibleTrigger>
        <TraceLine>
          <TraceIcon>
            <KeylineIcon icon={Brain} />
          </TraceIcon>
          <TraceTitle>{t("chat.thinking.trace")}</TraceTitle>
        </TraceLine>
      </TraceCollapsibleTrigger>
      <TraceCollapsibleContent>
        <p className="whitespace-pre-wrap break-words leading-relaxed">{thinking}</p>
      </TraceCollapsibleContent>
    </TraceCollapsible>
  );
}

/* One finished tool call. The line says what happened, the id is secondary
 * text, and the arguments are the small, wrapping, height-capped code block
 * shadcn recommends for Trace output. */
function ToolCallTrace({ call }: { call: CompletedToolCall }) {
  const t = useT();
  const lines = useHighlightedCode(call.arguments, "json");
  return (
    <TraceCollapsible>
      <TraceCollapsibleTrigger>
        <TraceLine>
          <TraceIcon>
            <KeylineIcon icon={Wrench} />
          </TraceIcon>
          <TraceTitle>{t("chat.toolCall.called", { name: call.name })}</TraceTitle>
          {call.id !== "" ? <TraceDescription>{call.id}</TraceDescription> : null}
        </TraceLine>
      </TraceCollapsibleTrigger>
      <TraceCollapsibleContent>
        <CodeBlock size="sm">
          <CodeBlockHeader>
            <CodeBlockTitle>{t("chat.toolCall.arguments")}</CodeBlockTitle>
            <CodeBlockActions>
              <CodeBlockCopyButton value={call.arguments} />
            </CodeBlockActions>
          </CodeBlockHeader>
          <CodeBlockContent wrap className="max-h-64">
            {lines.map((line, index) => (
              <CodeBlockLine key={index}>{line}</CodeBlockLine>
            ))}
          </CodeBlockContent>
        </CodeBlock>
      </TraceCollapsibleContent>
    </TraceCollapsible>
  );
}

export interface BodyProps {
  client: MatrixClient;
  event: MatrixEvent;
  content: Record<string, unknown>;
  me: string;
  onOpenImage: (url: string) => void;
}

/** What a message says or carries. */
export function MessageBody({ client, event, content, me, onOpenImage }: BodyProps) {
  const t = useT();
  if (event.isRedacted()) return <p className="text-[13.5px] text-faint italic">{t("chat.message.deleted")}</p>;
  if (event.isDecryptionFailure()) {
    return (
      <p className="flex items-center gap-1.5 text-[13.5px] text-muted italic">
        <KeylineIcon icon={Lock} className="size-4" />
        {t("chat.message.undecryptable")}
      </p>
    );
  }
  if (event.getType() === EventType.RoomMessageEncrypted || event.isBeingDecrypted()) {
    return <p className="text-[13.5px] text-faint italic">{t("chat.message.decrypting")}</p>;
  }
  if (event.getType() === EventType.Sticker) return <Picture client={client} event={event} content={content} me={me} onOpen={onOpenImage} />;
  if (event.getType() === OFFICE_COMMENT_EVENT) return <OfficeComment content={content} />;
  const msgtype = content["msgtype"];
  const body = typeof content["body"] === "string" ? content["body"] : "";
  const thinking = typeof content["org.losos.thinking"] === "string" ? content["org.losos.thinking"] : "";
  const toolCalls = toolCallsOf(content);
  // Traces sit above the answer in their own group. The message's body and
  // its status line stay exactly what they were before traces existed.
  const trace =
    thinking.trim() !== "" || toolCalls.length > 0 ? (
      <Trace className="mb-1.5">
        {thinking.trim() !== "" ? <ThinkingTrace thinking={thinking} /> : null}
        {toolCalls.map((call, index) => (
          <ToolCallTrace key={`${call.id}-${index}`} call={call} />
        ))}
      </Trace>
    ) : null;
  const answer = (() => {
    switch (msgtype) {
      case "m.image":
        return <Picture client={client} event={event} content={content} me={me} onOpen={onOpenImage} />;
      case "m.video":
        return <Playable client={client} content={content} video />;
      case "m.audio":
        return <Playable client={client} content={content} video={false} />;
      case "m.file":
        return <FileCard client={client} event={event} content={content} />;
      case "m.emote":
        return (
          <p className="text-[14.5px] leading-relaxed break-words whitespace-pre-wrap italic">
            * {event.sender?.name ?? event.getSender()} <RichText text={body} me={me} />
          </p>
        );
      case "m.notice":
        return <MarkdownText text={body} me={me} className="text-muted" />;
      case "m.location": {
        const geo = typeof content["geo_uri"] === "string" ? content["geo_uri"] : "";
        const [lat, lon] = geo.replace(/^geo:/, "").split(/[,;]/);
        const href = lat !== undefined && lon !== undefined ? `https://www.openstreetmap.org/?mlat=${lat}&mlon=${lon}#map=16/${lat}/${lon}` : null;
        return (
          <p className="text-[14.5px]">
            {t("chat.message.location")}{" "}
            {href !== null && (
              <a href={href} target="_blank" rel="noreferrer noopener" className="text-accent underline">
                {lat}, {lon}
              </a>
            )}
          </p>
        );
      }
      default:
        return <GifOrText content={content} text={body} me={me} />;
    }
  })();
  return trace !== null ? <div>{trace}{answer}</div> : answer;
}
