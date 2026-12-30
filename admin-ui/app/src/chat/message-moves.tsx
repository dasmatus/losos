/* What can be done to one message in LosOS Chat: its hover toolbar and its
 * right-click menu. */

import { type MatrixClient, EventType, RelationType, type Room } from "matrix-js-sdk";
import { CirclePlus, CloudUpload, Copy, CornerDownLeft, Delete, FaceSmile, Flag, MessageSquare, Pen } from "@keyline-icons/react";
import { openReport } from "@/components/report-dialog";
import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { copyText, type MenuBuilder } from "@/lib/context-menu";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { canMakeIssue, issueTitleFrom, newIssueHref, quotedFrom } from "@/lib/intents";
import { saveAttachment, useCloud } from "./cloud";
import { carriesFile, fileNameOf, infoOf, sourceOf } from "./message-body";
import { type Message, plainBody } from "./model";
import { QUICK_REACTIONS, type RowActions } from "./timeline";

/** What can be done to one message, shared by its hover toolbar and its
 *  right-click menu, so the two never offer different things. */
export function useMoves(client: MatrixClient, room: Room, item: Message, me: string) {
  const ev = item.event;
  const mine = ev.getSender() === me;
  const canRedact = mine || room.currentState.hasSufficientPowerLevelFor("redact", room.getMember(me)?.powerLevel ?? 0);
  const isText = typeof item.content["msgtype"] === "string" && ["m.text", "m.emote", "m.notice"].includes(item.content["msgtype"] as string);
  const live = !ev.isRedacted() && ev.status === null;
  const react = (key: string): void => {
    const already = item.reactions.find((r) => r.key === key)?.mine;
    if (already !== null && already !== undefined) return;
    void client.sendEvent(room.roomId, EventType.Reaction, {
      "m.relates_to": { rel_type: RelationType.Annotation, event_id: ev.getId() ?? "", key },
    });
  };
  const remove = (confirmText: string): void => {
    if (window.confirm(confirmText)) void client.redactEvent(room.roomId, ev.getId() ?? "");
  };
  const cloud = useCloud();
  const file = cloud && carriesFile(item.content);
  const save = (t: ReturnType<typeof useT>): void =>
    void saveAttachment(client, t, { eventId: ev.getId() ?? "", source: sourceOf(item.content), mime: infoOf(item.content).mimetype, name: fileNameOf(item.content) });
  return { ev, me, mine, canRedact, isText, live, react, remove, file, save };
}

/** The sign-in name behind a chat ID on this box's own server, else null. */
function boxName(sender: string, me: string): string | null {
  const server = (id: string) => id.slice(id.indexOf(":") + 1);
  return sender.startsWith("@") && server(sender) === server(me) ? sender.slice(1, sender.indexOf(":")) : null;
}

export function messageMenu(
  t: ReturnType<typeof useT>,
  moves: ReturnType<typeof useMoves>,
  actions: RowActions,
  sender: string,
): MenuBuilder {
  const { ev, mine, canRedact, isText, live, react, remove, file, save } = moves;
  return () => {
    if (!live) return null;
    const text = isText ? plainBody(ev.getContent()) : "";
    const copied = async (): Promise<void> => {
      if (await copyText(text)) toast.done(t("menu.copied"));
      else toast.error(t("menu.copyFailed"), undefined, { help: "index" });
    };
    return {
      label: t("chat.message.menu", { name: sender }),
      sections: [
        [
          { id: "reply", label: t("chat.message.reply"), icon: CornerDownLeft, hidden: actions.onReply === null, onSelect: () => actions.onReply?.(ev) },
          {
            id: "thread",
            label: t("chat.thread.reply"),
            icon: MessageSquare,
            hidden: actions.onThread === null || actions.onReply === null,
            onSelect: () => actions.onThread?.(ev.getId() ?? ""),
          },
          {
            kind: "submenu",
            id: "react",
            label: t("chat.reaction.add"),
            icon: FaceSmile,
            items: QUICK_REACTIONS.map((key) => ({ id: `react-${key}`, label: key, onSelect: () => react(key) })),
          },
          { id: "copy", label: t("menu.copy"), icon: Copy, hidden: text === "", onSelect: () => void copied() },
          { id: "save", label: t("together.save.action"), icon: CloudUpload, hidden: !file, onSelect: () => save(t) },
          {
            id: "make-issue",
            label: t("together.issue.make"),
            icon: CirclePlus,
            hidden: text === "" || !canMakeIssue(),
            onSelect: () =>
              window.open(newIssueHref({ title: issueTitleFrom(text), body: quotedFrom(text, t("together.issue.fromChat", { name: sender })) }), "_blank", "noopener"),
          },
        ],
        [
          { id: "edit", label: t("chat.message.edit"), icon: Pen, hidden: !(mine && isText) || actions.onEdit === null, onSelect: () => actions.onEdit?.(ev) },
          {
            id: "delete",
            label: t("chat.message.delete"),
            icon: Delete,
            danger: true,
            hidden: !canRedact,
            onSelect: () => remove(t("chat.message.deleteConfirm")),
          },
          {
            id: "report",
            label: t("report.action"),
            icon: Flag,
            hidden: mine,
            onSelect: () => openReport({ app: "chat", about: boxName(ev.getSender() ?? "", moves.me), ref: `${ev.getRoomId() ?? ""}/${ev.getId() ?? ""}` }),
          },
        ],
      ],
    };
  };
}

export function MessageToolbar({ moves, actions }: { moves: ReturnType<typeof useMoves>; actions: RowActions }) {
  const t = useT();
  const { ev, mine, canRedact, isText, live, remove } = moves;
  if (!live) return null;
  return (
    <div
      className="absolute -top-4 right-3 z-10 hidden items-center gap-0.5 rounded-control border border-line bg-surface p-0.5 shadow-card group-hover:flex group-focus-within:flex"
    >
      {actions.onReply !== null && (
        <Button variant="ghost" size="icon-sm" aria-label={t("chat.message.reply")} title={t("chat.message.reply")} onClick={() => actions.onReply?.(ev)}>
          <KeylineIcon icon={CornerDownLeft} className="size-4" />
        </Button>
      )}
      {actions.onThread !== null && actions.onReply !== null && (
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("chat.thread.reply")}
          title={t("chat.thread.reply")}
          onClick={() => actions.onThread?.(ev.getId() ?? "")}
        >
          <KeylineIcon icon={MessageSquare} className="size-4" />
        </Button>
      )}
      {mine && isText && actions.onEdit !== null && (
        <Button variant="ghost" size="icon-sm" aria-label={t("chat.message.edit")} title={t("chat.message.edit")} onClick={() => actions.onEdit?.(ev)}>
          <KeylineIcon icon={Pen} className="size-4" />
        </Button>
      )}
      {canRedact && (
        <Button
          variant="ghost"
          size="icon-sm"
          className="hover:text-crit"
          aria-label={t("chat.message.delete")}
          title={t("chat.message.delete")}
          onClick={() => remove(t("chat.message.deleteConfirm"))}
        >
          <KeylineIcon icon={Delete} className="size-4" />
        </Button>
      )}
    </div>
  );
}
