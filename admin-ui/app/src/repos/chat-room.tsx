import * as React from "react";
import { toast } from "@/components/ui/toast";
import { PaneSection } from "@/screens/settings/rows";
import { useT } from "@/lib/i18n-react";
import { git, makeChatRoom, roomLink, type Repo } from "./api";
import { failed, SwitchField } from "./parts";
import { ask } from "./questions";
import { useMe } from "./store";
import { useReadCard } from "./use-read";

/* The repository's room in LosOS Chat, for its administrators on a box
 * that runs chat. Turned on, the box makes the room as this person and
 * LosOS Repos posts pushes, pull requests, issues and checks into it
 * (backend/src/repos_rooms.rs). Turned off, the repository forgets the room;
 * the room and what was said in it stay in chat, and turning it on again
 * links the same room. */

export function ChatRoomSetting({ repo, reload }: { repo: Repo; reload: () => void }) {
  const t = useT();
  const me = useMe();
  const runs = useReadCard(ask.chat());
  const [busy, setBusy] = React.useState(false);
  if (runs !== true || me === null || me.matrix_id) return null;
  const room = repo.chat_room ?? null;
  const on = room !== null;

  return (
    <PaneSection title={t("git.room.title")}>
      <div className="flex max-w-xl flex-col gap-3 rounded-card border border-line bg-surface p-4" data-chat-room-setting={on ? "on" : "off"}>
        <SwitchField
          label={t("git.room.label")}
          description={t(repo.visibility === "public" ? "git.room.hintPublic" : "git.room.hintPrivate")}
          checked={on}
          disabled={busy}
          onChange={(next) => {
            if (busy) return;
            setBusy(true);
            const done = next ? makeChatRoom(repo.owner.login, repo.name) : git.editRepo(repo.owner.login, repo.name, { chat_room: "" });
            done.then(
              () => {
                setBusy(false);
                toast.success(t(next ? "git.room.made" : "git.room.unlinked"));
                reload();
              },
              (err: unknown) => {
                setBusy(false);
                failed(t("git.room.failed"), err);
              },
            );
          }}
        />
        {room !== null && (
          <a href={roomLink(room, repo.chat_via, me)} className="self-start text-[13px] text-accent hover:underline" data-chat-room-open>
            {t("git.room.open")}
          </a>
        )}
      </div>
    </PaneSection>
  );
}
