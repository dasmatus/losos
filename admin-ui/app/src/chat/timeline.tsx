import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import {
  ClientEvent,
  Direction,
  EventStatus,
  EventType,
  type MatrixClient,
  MatrixEvent,
  MatrixEventEvent,
  RelationType,
  type Room,
  RoomEvent,
  RoomStickyEventsEvent,
} from "matrix-js-sdk";
import { Masked } from "@/components/details";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { contextMenu } from "@/lib/context-menu";
import { getLocale, INTL_TAG } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { EmojiButton } from "@/emoji/emoji-button";
import { cn } from "@/lib/utils";
import { Avatar } from "./avatar";
import { MessageToolbar, messageMenu, useMoves } from "./message-moves";
import { callable, callEnded, callEvent, useCalls } from "./calls";
import { MessageBody } from "./message-body";
import { buildItems, continues, type Item, type Message, memberName, plainBody, shownName, useEmitted } from "./model";
import { typingLabel, typingMembers } from "./typing";
import { useTypingTick } from "./use-typing";
import { ChatPerson } from "./who";
import { FaceSmilePlus, MessageSquare } from "@keyline-icons/react";

export const QUICK_REACTIONS = ["👍", "❤️", "😂", "🎉", "😮", "😢", "🙏", "👀"] as const;

export const TIMELINE_EVENTS = [
  RoomEvent.Timeline,
  RoomEvent.TimelineReset,
  RoomEvent.Redaction,
  RoomEvent.LocalEchoUpdated,
  RoomEvent.Receipt,
  MatrixEventEvent.Decrypted,
  ClientEvent.Event,
  // Who is in the room's call (rtc.ts).
  RoomStickyEventsEvent.Update,
] as const;

export interface RowActions {
  /** Null, like the two below, where nothing more can be written. */
  onReply: ((event: MatrixEvent) => void) | null;
  onEdit: ((event: MatrixEvent) => void) | null;
  onThread: ((rootId: string) => void) | null;
  onOpenImage: (url: string) => void;
}

const clock = (ts: number): string =>
  new Intl.DateTimeFormat(INTL_TAG[getLocale()], { hour: "2-digit", minute: "2-digit" }).format(ts);

const day = (ts: number): string =>
  new Intl.DateTimeFormat(INTL_TAG[getLocale()], { weekday: "long", day: "numeric", month: "long" }).format(ts);

function sameDay(a: number, b: number): boolean {
  return new Date(a).toDateString() === new Date(b).toDateString();
}

/** The message a reply quotes, from the room or fetched once. */
function useQuoted(client: MatrixClient, room: Room, id: string | null): MatrixEvent | null | "missing" {
  const [found, setFound] = React.useState<MatrixEvent | null | "missing">(() => (id === null ? null : (room.findEventById(id) ?? null)));
  React.useEffect(() => {
    if (id === null) return;
    const local = room.findEventById(id);
    if (local !== undefined) {
      setFound(local);
      return;
    }
    let live = true;
    client
      .fetchRoomEvent(room.roomId, id)
      .then(async (raw) => {
        const ev = new MatrixEvent(raw);
        await client.decryptEventIfNeeded(ev);
        if (live) setFound(ev);
      })
      .catch(() => live && setFound("missing"));
    return () => {
      live = false;
    };
  }, [client, room, id]);
  return found;
}

function ReplyQuote({ client, room, id }: { client: MatrixClient; room: Room; id: string }) {
  const t = useT();
  const quoted = useQuoted(client, room, id);
  const text =
    quoted === null
      ? "…"
      : quoted === "missing"
        ? t("chat.reply.missing")
        : quoted.isRedacted()
          ? t("chat.message.deleted")
          : plainBody(quoted.getContent()) || t("chat.reply.attachment");
  const who = quoted !== null && quoted !== "missing" ? (memberName(room, quoted.getSender() ?? "")) : null;
  return (
    <div className="mb-1 max-w-md border-l-2 border-accent pl-2 text-[12.5px] leading-snug text-muted">
      {who !== null && <span className="font-medium text-ink">{who} </span>}
      <span className="line-clamp-2"><Masked text={text} /></span>
    </div>
  );
}

function ReactionBar({ client, room, item }: { client: MatrixClient; room: Room; item: Message }) {
  const t = useT();
  if (item.reactions.length === 0) return null;
  const toggle = (key: string, mine: MatrixEvent | null): void => {
    if (mine !== null) {
      void client.redactEvent(room.roomId, mine.getId() ?? "");
    } else {
      void client.sendEvent(room.roomId, EventType.Reaction, {
        "m.relates_to": { rel_type: RelationType.Annotation, event_id: item.event.getId() ?? "", key },
      });
    }
  };
  return (
    <div className="mt-1 flex flex-wrap gap-1">
      {item.reactions.map((reaction) => {
        const names = reaction.senders.map((id) => memberName(room, id)).join(", ");
        return (
          <button
            key={reaction.key}
            type="button"
            title={t("chat.reaction.who", { names })}
            aria-pressed={reaction.mine !== null}
            onClick={() => toggle(reaction.key, reaction.mine)}
            className={cn(
              "inline-flex h-6 items-center gap-1 rounded-full border px-2 text-[12.5px]",
              reaction.mine !== null ? "border-accent bg-accent-wash text-accent" : "border-line bg-surface text-ink hover:bg-sunk",
            )}
          >
            <span>{reaction.key}</span>
            <span className="tabular-nums">{reaction.count}</span>
          </button>
        );
      })}
    </div>
  );
}

/** The quick reactions in a pill under a message, shown while the pointer
 *  or the focus is on it. It hangs below the row, over the gap to the next
 *  one, so it never covers the message's own text. A reaction of yours is
 *  lit, and pressing it again takes it back. */
function QuickReactions({ client, room, item, live }: { client: MatrixClient; room: Room; item: Message; live: boolean }) {
  const t = useT();
  if (!live) return null;
  const toggle = (key: string): void => {
    const mine = item.reactions.find((r) => r.key === key)?.mine ?? null;
    if (mine !== null) {
      void client.redactEvent(room.roomId, mine.getId() ?? "");
    } else {
      void client.sendEvent(room.roomId, EventType.Reaction, {
        "m.relates_to": { rel_type: RelationType.Annotation, event_id: item.event.getId() ?? "", key },
      });
    }
  };
  return (
    <div
      role="group"
      aria-label={t("chat.reaction.pick")}
      data-slot="quick-reactions"
      className={cn(
        "pointer-events-none absolute top-full left-15 z-10 flex -translate-y-1 items-center gap-0.5 rounded-full border border-line bg-surface p-0.5 opacity-0 shadow-card",
        "transition-opacity duration-150 motion-reduce:transition-none",
        "group-hover:pointer-events-auto group-hover:opacity-100 group-focus-within:pointer-events-auto group-focus-within:opacity-100",
        "has-data-popup-open:pointer-events-auto has-data-popup-open:opacity-100",
      )}
    >
      {QUICK_REACTIONS.map((key) => {
        const mine = (item.reactions.find((r) => r.key === key)?.mine ?? null) !== null;
        return (
          <button
            key={key}
            type="button"
            aria-pressed={mine}
            title={key}
            onClick={() => toggle(key)}
            className={cn(
              "grid size-6 place-items-center rounded-full text-[14px] leading-none transition-transform duration-150 hover:scale-125 hover:bg-sunk motion-reduce:transition-none motion-reduce:hover:scale-100",
              mine && "bg-accent-wash",
            )}
          >
            {key}
          </button>
        );
      })}
      <EmojiButton
        label={t("emoji.react")}
        side="bottom"
        onPick={toggle}
        render={
          <button type="button" className="grid size-6 place-items-center rounded-full text-muted hover:bg-sunk hover:text-ink data-popup-open:bg-sunk">
            <KeylineIcon icon={FaceSmilePlus} className="size-3.5" />
          </button>
        }
      />
    </div>
  );
}

function SendState({ client, room, event }: { client: MatrixClient; room: Room; event: MatrixEvent }) {
  const t = useT();
  if (event.status === EventStatus.NOT_SENT) {
    return (
      <p className="mt-0.5 text-[12px] text-crit">
        {t("chat.message.notSent")}{" "}
        <button type="button" className="underline" onClick={() => void client.resendEvent(event, room)}>
          {t("chat.message.retry")}
        </button>
      </p>
    );
  }
  if (event.status !== null && event.status !== EventStatus.SENT) {
    return <p className="mt-0.5 text-[12px] text-faint">{t("chat.message.sending")}</p>;
  }
  return null;
}

export interface MessageRowProps {
  client: MatrixClient;
  room: Room;
  item: Message;
  grouped: boolean;
  me: string;
  actions: RowActions;
  seenBy: string[];
}

export function MessageRow({ client, room, item, grouped, me, actions, seenBy }: MessageRowProps) {
  const t = useT();
  const ev = item.event;
  const sender = ev.getSender() ?? "";
  const member = room.getMember(sender);
  const name = memberName(room, sender);
  const moves = useMoves(client, room, item, me);
  return (
    <div
      ref={contextMenu(messageMenu(t, moves, actions, name))}
      className={cn("group relative flex gap-3 px-4 hover:bg-sunk/60 focus-within:bg-sunk/60", grouped ? "py-0.5" : "pt-3 pb-0.5")}
      data-event-id={ev.getId()}
    >
      <div className="w-8 shrink-0">
        {!grouped && <ChatPerson client={client} id={sender} name={name} picture><Avatar client={client} id={sender} name={name} mxc={member?.getMxcAvatarUrl()} /></ChatPerson>}
      </div>
      <div className="min-w-0 flex-1">
        {!grouped && (
          <p className="flex items-baseline gap-2">
            <ChatPerson client={client} id={sender} name={name}><span className="text-[13.5px] font-semibold">{name}</span></ChatPerson>
            <time className="text-[11.5px] text-faint tabular-nums" dateTime={new Date(ev.getTs()).toISOString()}>
              {clock(ev.getTs())}
            </time>
          </p>
        )}
        {item.replyTo !== null && <ReplyQuote client={client} room={room} id={item.replyTo} />}
        <MessageBody client={client} event={ev} content={item.content} me={me} onOpenImage={actions.onOpenImage} />
        {item.edited && <span className="text-[11.5px] text-faint">{t("chat.message.edited")}</span>}
        <ReactionBar client={client} room={room} item={item} />
        {item.thread !== null && actions.onThread !== null && (
          <button
            type="button"
            onClick={() => actions.onThread?.(ev.getId() ?? "")}
            className="mt-1 inline-flex items-center gap-1.5 rounded-control border border-line bg-surface px-2 py-1 text-[12.5px] text-accent hover:bg-accent-wash"
          >
            <KeylineIcon icon={MessageSquare} className="size-3.5" />
            {t("chat.thread.replies", { count: item.thread.count })}
          </button>
        )}
        <SendState client={client} room={room} event={ev} />
        {seenBy.length > 0 && (
          <div className="mt-1 flex items-center justify-end gap-0.5" title={t("chat.receipt.seen", { names: seenBy.map((id) => memberName(room, id)).join(", ") })}>
            {seenBy.slice(0, 5).map((id) => (
              <Avatar key={id} client={client} id={id} name={memberName(room, id)} mxc={room.getMember(id)?.getMxcAvatarUrl()} size={16} className="size-4 text-[9px]" />
            ))}
          </div>
        )}
      </div>
      <MessageToolbar moves={moves} actions={actions} />
      <QuickReactions client={client} room={room} item={item} live={moves.live} />
    </div>
  );
}

/* A call's start, with Join while it lasts, and its end. */
function CallNotice({ room, event, who }: { room: Room; event: MatrixEvent; who: string }) {
  const t = useT();
  const calls = useCalls();
  const said = callEvent(room, event);
  if (said === null) return null;
  if (said.state === "ended") return <p className="px-4 py-1 pl-15 text-[12.5px] text-faint">{t("calls.ended")}</p>;
  const open = calls.available && callable(room) && calls.active === null && !callEnded(room, said.call);
  return (
    <p className="flex items-center gap-2 px-4 py-1 pl-15 text-[12.5px] text-faint" data-call-notice={said.call}>
      {t("chat.notice.called", { who })}
      {open && (
        <Button size="xs" variant="secondary" onClick={() => calls.join(room.roomId, said.call, said.video)}>
          {t("calls.join")}
        </Button>
      )}
    </p>
  );
}

function NoticeRow({ room, event }: { room: Room; event: MatrixEvent }) {
  const t = useT();
  const who = memberName(room, event.getSender() ?? "");
  const content = event.getContent();
  if (event.getType() === "org.losos.call" || event.getType() === EventType.RTCNotification) return <CallNotice room={room} event={event} who={who} />;
  let text: string | null = null;
  switch (event.getType()) {
    case EventType.RoomMember: {
      const target = (content["displayname"] as string | undefined) ?? shownName(event.getStateKey() ?? "");
      const before = event.getPrevContent()["membership"];
      const membership = content["membership"];
      if (membership === "join" && before === "join") text = null;
      else if (membership === "join") text = t("chat.notice.joined", { who: target });
      else if (membership === "invite") text = t("chat.notice.invited", { who, target });
      else if (membership === "leave" && event.getStateKey() === event.getSender()) text = t("chat.notice.left", { who: target || who });
      else if (membership === "leave") text = t("chat.notice.removed", { who, target: shownName(event.getStateKey() ?? "") });
      else if (membership === "ban") text = t("chat.notice.banned", { who, target: shownName(event.getStateKey() ?? "") });
      break;
    }
    case EventType.RoomName:
      text = t("chat.notice.named", { who, name: String(content["name"] ?? "") });
      break;
    case EventType.RoomTopic:
      text = t("chat.notice.topic", { who, topic: String(content["topic"] ?? "") });
      break;
    case EventType.RoomEncryption:
      text = t("chat.notice.encrypted");
      break;
    case EventType.RoomCreate:
      text = t("chat.notice.created", { who });
      break;
    case EventType.RoomAvatar:
      text = t("chat.notice.avatar", { who });
      break;
    case EventType.CallInvite:
      text = t("chat.notice.called", { who });
      break;
    case EventType.CallHangup:
      text = t("chat.notice.hungUp", { who });
      break;
  }
  if (text === null) return null;
  return <p className="px-4 py-1 pl-15 text-[12.5px] text-faint">{text}</p>;
}

/** Who has read up to each event, for the last message they read. */
function receipts(room: Room, items: Item[], me: string): Map<string, string[]> {
  const out = new Map<string, string[]>();
  const placed = new Set<string>([me]);
  for (let i = items.length - 1; i >= 0; i -= 1) {
    const item = items[i];
    if (item?.kind !== "message") continue;
    const readers = room.getUsersReadUpTo(item.event).filter((id) => !placed.has(id) && id !== item.event.getSender());
    for (const id of readers) placed.add(id);
    if (readers.length > 0) out.set(item.event.getId() ?? "", readers);
  }
  return out;
}

export interface ItemListProps {
  client: MatrixClient;
  room: Room;
  items: Item[];
  me: string;
  actions: RowActions;
  showReceipts?: boolean;
}

/** A run of items, with day lines between days. */
export function ItemList({ client, room, items, me, actions, showReceipts = true }: ItemListProps) {
  const seen = showReceipts ? receipts(room, items, me) : new Map<string, string[]>();
  return (
    <>
      {items.map((item, index) => {
        const prev = items[index - 1];
        const newDay = prev === undefined || !sameDay(prev.event.getTs(), item.event.getTs());
        return (
          <React.Fragment key={item.event.getId() ?? item.event.getTxnId() ?? index}>
            {newDay && (
              <div className="my-3 flex items-center gap-3 px-4 text-[12px] font-medium text-faint">
                <span className="h-px flex-1 bg-hair" />
                {day(item.event.getTs())}
                <span className="h-px flex-1 bg-hair" />
              </div>
            )}
            {item.kind === "notice" ? (
              <NoticeRow room={room} event={item.event} />
            ) : (
              <MessageRow
                client={client}
                room={room}
                item={item}
                grouped={!newDay && continues(prev, item)}
                me={me}
                actions={actions}
                seenBy={seen.get(item.event.getId() ?? "") ?? []}
              />
            )}
          </React.Fragment>
        );
      })}
    </>
  );
}

/** Keep a scroller at the bottom while it is there, and keep the reader's
 *  place when older events load above. */
export function useStickToBottom(ref: React.RefObject<HTMLDivElement | null>, deps: unknown[]): { atBottom: React.RefObject<boolean>; keepPlace: () => () => void } {
  const atBottom = React.useRef(true);
  React.useEffect(() => {
    const box = ref.current;
    if (box === null) return;
    const onScroll = (): void => {
      atBottom.current = box.scrollHeight - box.scrollTop - box.clientHeight < 40;
    };
    box.addEventListener("scroll", onScroll, { passive: true });
    return () => box.removeEventListener("scroll", onScroll);
  }, [ref]);
  React.useLayoutEffect(() => {
    const box = ref.current;
    if (box !== null && atBottom.current) box.scrollTop = box.scrollHeight;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, deps);
  const keepPlace = (): (() => void) => {
    const box = ref.current;
    const before = box === null ? 0 : box.scrollHeight - box.scrollTop;
    return () => {
      if (box !== null) box.scrollTop = box.scrollHeight - before;
    };
  };
  return { atBottom, keepPlace };
}

export interface RoomTimelineProps {
  client: MatrixClient;
  room: Room;
  me: string;
  actions: RowActions;
}

/** A room's main timeline: back-pagination at the top, read receipts as
 *  the person reads, who is typing at the bottom. */
export function RoomTimeline({ client, room, me, actions }: RoomTimelineProps) {
  const t = useT();
  const tick = useEmitted(room, TIMELINE_EVENTS);
  const tock = useEmitted(client, [MatrixEventEvent.Decrypted]);
  const typing = useTypingTick(client);
  const timeline = room.getLiveTimeline();
  const events = timeline.getEvents();
  const items = React.useMemo(() => buildItems(events, me), [events, events.length, me, tick, tock]);
  const box = React.useRef<HTMLDivElement>(null);
  const { keepPlace } = useStickToBottom(box, [items.length, room.roomId, tick]);
  const [loading, setLoading] = React.useState(false);
  const [start, setStart] = React.useState(false);

  React.useEffect(() => setStart(false), [room.roomId]);

  const loadOlder = React.useCallback(async () => {
    if (loading || start) return;
    setLoading(true);
    const restore = keepPlace();
    try {
      const more = await client.paginateEventTimeline(room.getLiveTimeline(), { backwards: true, limit: 30 });
      if (!more || room.getLiveTimeline().getPaginationToken(Direction.Backward) === null) setStart(true);
    } catch {
      /* try again on the next scroll */
    } finally {
      setLoading(false);
      requestAnimationFrame(restore);
    }
  }, [client, room, loading, start, keepPlace]);

  // A short room fills the view by itself: keep loading until it scrolls.
  React.useEffect(() => {
    const el = box.current;
    if (el !== null && el.scrollHeight <= el.clientHeight + 10 && !start) void loadOlder();
  }, [items.length, start, loadOlder]);

  // Read receipts: the newest event, once the page is in front.
  React.useEffect(() => {
    const last = [...events].reverse().find((ev) => ev.getId()?.startsWith("$") === true);
    if (last === undefined || document.hidden) return;
    if (room.hasUserReadEvent(me, last.getId() ?? "")) return;
    void client.sendReadReceipt(last).catch(() => undefined);
  }, [client, room, me, events, events.length, tick]);
  React.useEffect(() => {
    const onVisible = (): void => {
      const last = room.getLiveTimeline().getEvents().at(-1);
      if (!document.hidden && last !== undefined && last.getId()?.startsWith("$") === true) void client.sendReadReceipt(last).catch(() => undefined);
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => document.removeEventListener("visibilitychange", onVisible);
  }, [client, room]);

  const typers = React.useMemo(
    () => typingMembers(room, me),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [room, me, typing],
  );

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div
        ref={box}
        className="min-h-0 flex-1 overflow-y-auto pb-8"
        onScroll={(event) => {
          if (event.currentTarget.scrollTop < 200) void loadOlder();
        }}
        role="log"
        aria-live="polite"
        aria-label={t("chat.timeline.label")}
      >
        {start ? (
          <p className="px-4 pt-6 pb-2 text-center text-[12.5px] text-faint">{t("chat.timeline.start")}</p>
        ) : (
          <div className="flex justify-center py-3">{loading && <Spinner size={16} label={t("chat.timeline.loading")} />}</div>
        )}
        <ItemList client={client} room={room} items={items} me={me} actions={actions} />
      </div>
      <p className="h-5 truncate px-4 text-[12px] text-muted" aria-live="polite">
        {typingLabel(typers, t)}
      </p>
    </div>
  );
}
