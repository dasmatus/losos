import * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { Direction, type MatrixClient, type MatrixEvent, type Room } from "matrix-js-sdk";
import { Spinner } from "@/components/ui/spinner";
import { useT } from "@/lib/i18n-react";
import { Composer } from "./composer";
import { buildItems, roomName, threadRootOf, useEmitted } from "./model";
import { ItemList, type RowActions, TIMELINE_EVENTS, useStickToBottom } from "./timeline";
import { useSwitchedToSdsmm } from "./secure/send-lock";
import { decrypted } from "./threads";
import { Button } from "@/components/ui/button";
import { ArrowLeft } from "@keyline-icons/react";

function ThreadView({ client, room, root, me, actions }: { client: MatrixClient; room: Room; root: string; me: string; actions: RowActions }) {
  const t = useT();
  const tick = useEmitted(room, TIMELINE_EVENTS);
  const [fetched, setFetched] = React.useState<MatrixEvent[] | null>(null);
  const [replyTo, setReplyTo] = React.useState<MatrixEvent | null>(null);
  const [editing, setEditing] = React.useState<MatrixEvent | null>(null);

  React.useEffect(() => {
    let live = true;
    setFetched(null);
    (async () => {
      const out: MatrixEvent[] = [];
      const first = room.findEventById(root) ?? (await decrypted(client, await client.fetchRoomEvent(room.roomId, root)));
      out.push(first);
      let from: string | null = null;
      for (let page = 0; page < 10; page += 1) {
        const answer = await client.relations(room.roomId, root, "m.thread", null, { dir: Direction.Backward, limit: 50, ...(from !== null ? { from } : {}) });
        out.push(...answer.events);
        from = answer.nextBatch ?? null;
        if (from === null) break;
      }
      if (live) setFetched(out);
    })().catch(() => live && setFetched([]));
    return () => {
      live = false;
    };
  }, [client, room, root]);

  const items = React.useMemo(() => {
    const byId = new Map<string, MatrixEvent>();
    for (const ev of [...(fetched ?? []), ...room.getLiveTimeline().getEvents()]) byId.set(ev.getId() ?? ev.getTxnId() ?? "", ev);
    const all = [...byId.values()].sort((a, b) => a.getTs() - b.getTs());
    return buildItems(all, me, root);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [fetched, room, me, root, tick]);

  const latest = React.useMemo(() => {
    const replies = room.getLiveTimeline().getEvents().filter((ev) => threadRootOf(ev) === root);
    return replies.at(-1)?.getId() ?? items.at(-1)?.event.getId() ?? null;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [room, root, items, tick]);

  const box = React.useRef<HTMLDivElement>(null);
  useStickToBottom(box, [items.length]);
  const switched = useSwitchedToSdsmm(client, room);
  const threadActions: RowActions = { ...actions, onThread: null, onReply: switched ? null : setReplyTo, onEdit: switched ? null : setEditing };

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div ref={box} className="min-h-0 flex-1 overflow-y-auto pb-8" role="log" aria-label={t("chat.thread.label")}>
        {fetched === null ? (
          <div className="flex justify-center p-6"><Spinner size={18} label={t("chat.timeline.loading")} /></div>
        ) : (
          <ItemList client={client} room={room} items={items} me={me} actions={threadActions} showReceipts={false} />
        )}
      </div>
      {!switched && (
        <Composer
          client={client}
          room={room}
          threadRoot={root}
          threadLatest={latest}
          replyTo={replyTo}
          editing={editing}
          onDone={() => {
            setReplyTo(null);
            setEditing(null);
          }}
          placeholder={t("chat.thread.placeholder")}
        />
      )}
    </div>
  );
}

export interface ThreadPanelProps {
  client: MatrixClient;
  room: Room;
  root: string;
  me: string;
  actions: RowActions;
  onClose: () => void;
}

/** One thread, in its room's place; the conversation list has the others. */
export function ThreadPanel({ client, room, root, me, actions, onClose }: ThreadPanelProps) {
  const t = useT();
  return (
    <section aria-label={t("chat.thread.one")} className="flex min-h-0 min-w-0 flex-1 flex-col">
      <header className="flex h-14 shrink-0 items-center gap-2 border-b border-hair px-2 sm:px-4">
        <Button variant="ghost" size="icon-sm" aria-label={t("chat.thread.close")} title={t("chat.thread.close")} onClick={onClose}>
          <KeylineIcon icon={ArrowLeft} className="size-4" />
        </Button>
        <div className="min-w-0 flex-1">
          <h2 className="truncate text-[14.5px] font-semibold">{t("chat.thread.one")}</h2>
          <p className="truncate text-[12px] text-muted">{roomName(room)}</p>
        </div>
      </header>
      <ThreadView key={root} client={client} room={room} root={root} me={me} actions={actions} />
    </section>
  );
}
