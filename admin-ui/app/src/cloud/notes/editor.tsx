import * as React from "react";
import type { EditorView } from "@codemirror/view";
import { HintMark } from "@/components/hint";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge, StatusDot } from "@/components/ui/badge";
import { useT } from "@/lib/i18n-react";
import type { Vault } from "@/notes/vault";
import { getReach, subscribeReach } from "@/offline/reachability";
import type { DocMeta } from "../collab/api";
import { CollabEditor, type Presence } from "../collab/editor";
import { Faces } from "../collab/faces";
import { accentFor } from "../collab/people";
import { joinRoom, textOf, useRoom, type Connection } from "../collab/room";
import { explain } from "../dialogs";
import { document } from "../questions";
import { EditorQuickActions } from "../quick-text";
import { useAnswer } from "../reading";
import { noteWords, onText, onView } from "./editing";
import { OfflineNoteEditor } from "./offline-editor";

interface NoteEditorProps {
  file: number;
  name: string;
  /** The note, a path in LosOS Cloud. */
  path: string;
  vault: React.RefObject<Vault | null>;
  onLive: (text: string) => void;
  preview: React.ReactNode;
}

export function NoteEditor(props: NoteEditorProps) {
  const reach = React.useSyncExternalStore(subscribeReach, getReach, () => "unknown" as const);
  // The editor before stays until the other one can be drawn.
  const offline = React.useDeferredValue(reach === "offline");
  return offline ? <OfflineNoteEditor {...props} /> : <OnlineEditor {...props} />;
}

function OnlineEditor(props: NoteEditorProps) {
  // The text comes while the box says who is here.
  React.useState(() => joinRoom(props.file));
  const { value: meta, error } = useAnswer(document(props.file));
  if (meta !== null) return <SharedEditor {...props} meta={meta} />;
  return (
    <Alert variant="crit">
      <AlertDescription>{explain(error)}</AlertDescription>
    </Alert>
  );
}

function SharedEditor({ file, name, path, vault, onLive, preview, meta }: NoteEditorProps & { meta: DocMeta }) {
  const t = useT();
  const room = useRoom(file);
  const [connection, setConnection] = React.useState<Connection>(room.connection);
  const [people, setPeople] = React.useState<Presence[]>([]);
  const [view, setView] = React.useState<EditorView | null>(null);
  const { name: person, address } = meta.me;
  const me = React.useMemo(() => ({ name: person, address, accent: accentFor(person) }), [person, address]);
  const liveRef = React.useRef(onLive);
  liveRef.current = onLive;
  const extensions = React.useMemo(
    () => [
      noteWords(() => vault.current, path),
      onText((text) => liveRef.current(text)),
      onView(setView),
    ],
    [vault, path],
  );
  React.useEffect(() => {
    if (room.connection === "live") liveRef.current(textOf(room).toString());
  }, [room]);

  const dot = connection === "live" ? "ok" : connection === "offline" ? "warn" : "pending";
  return (
    <div className="flex flex-col gap-3" data-note-editor>
      <div className="flex flex-wrap items-center gap-3">
        <Faces people={people} me={me.address} />
        <Badge variant={dot === "ok" ? "ok" : dot === "warn" ? "warn" : "neutral"} data-connection={connection}>
          <StatusDot state={dot} />
          <span role="status">{t(connection === "live" ? "collab.status.live" : connection === "offline" ? "collab.status.offline" : "collab.status.connecting")}</span>
        </Badge>
        <HintMark text={t("notes.edit.hint")} />
      </div>
      <div className="grid gap-4 xl:grid-cols-2">
        <CollabEditor
          room={room}
          me={me}
          readOnly={false}
          label={t("collab.label", { name })}
          placeholderText={t("notes.edit.placeholder")}
          onConnection={setConnection}
          onPresence={setPeople}
          onEdited={() => {}}
          extensions={extensions}
          className="min-h-[55dvh]"
        />
        <div className="hidden rounded-card border border-hair bg-surface px-7 py-5 xl:block" aria-label={t("notes.edit.preview")} data-note-preview>
          {preview}
        </div>
      </div>
      <EditorQuickActions view={view} app="notes" path={path} title={name} vault={() => vault.current} />
    </div>
  );
}
