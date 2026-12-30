import * as React from "react";
import { defaultKeymap, indentWithTab } from "@codemirror/commands";
import { Compartment, EditorState, type Extension } from "@codemirror/state";
import { EditorView, keymap, placeholder } from "@codemirror/view";
import { yCollab, yUndoManagerKeymap } from "y-codemirror.next";
import type { WebsocketProvider } from "y-websocket";
import * as Y from "yjs";
import { cn } from "@/lib/utils";
import { remoteCursors, type PresenceUser } from "./cursors";
import { proseSurface } from "./prose-surface";
import { textOf, type Connection, type Room } from "./room";

/* The editor itself: CodeMirror on one Yjs text, kept in step with the box
 * over y-websocket (backend/src/cloud/collab/routes.rs).
 *
 * In a shadow root, as components/code-editor.tsx is and for the same
 * reason: CodeMirror's styles then go in as constructed stylesheets, which
 * the page's `style-src 'self'` allows, where a <style> element is refused.
 * The text is the file: what is typed here is written back to the file on
 * the box that holds it a moment after the typing stops. */

export interface Edited {
  name: string;
  address: string;
  at: number;
}

export interface Presence {
  client: number;
  user: PresenceUser;
}

export interface CollabEditorProps {
  /** The file's shared text (room.ts), which the page holds. */
  room: Room;
  me: PresenceUser;
  readOnly: boolean;
  label: string;
  placeholderText: string;
  onConnection: (state: Connection) => void;
  onPresence: (people: Presence[]) => void;
  onEdited: (edit: Edited | null) => void;
  className?: string;
  /** How the text looks and what it is read as (./language.ts); Markdown
   * without one. Read when the editor starts. */
  look?: Extension;
  /** More CodeMirror extensions, after the editor's own: Notes adds link
   * completion and a listener that renders the text beside it. Read when
   * the editor starts. */
  extensions?: readonly Extension[];
}

export function CollabEditor({
  room,
  me,
  readOnly,
  label,
  placeholderText,
  onConnection,
  onPresence,
  onEdited,
  className,
  look,
  extensions,
}: CollabEditorProps) {
  const hostRef = React.useRef<HTMLDivElement>(null);
  const viewRef = React.useRef<EditorView | null>(null);
  const editable = React.useRef(new Compartment());
  const callbacks = React.useRef({ onConnection, onPresence, onEdited });
  callbacks.current = { onConnection, onPresence, onEdited };
  const meRef = React.useRef(me);
  meRef.current = me;
  const extra = React.useRef(extensions);
  extra.current = extensions;
  const lookRef = React.useRef(look);
  lookRef.current = look;
  const awarenessRef = React.useRef<WebsocketProvider["awareness"] | null>(null);

  React.useEffect(() => {
    const host = hostRef.current;
    if (host === null) return;
    const { doc, provider } = room;
    const ytext = textOf(room);
    const meta = doc.getMap<Edited>("meta");
    const awareness = provider.awareness;
    awareness.setLocalStateField("user", meRef.current);
    awarenessRef.current = awareness;
    const unfollow = room.follow((now) => callbacks.current.onConnection(now));

    const people = () => {
      const out: Presence[] = [];
      awareness.getStates().forEach((state, client) => {
        const user = (state as { user?: PresenceUser }).user;
        if (user !== undefined && typeof user.name === "string") out.push({ client, user });
      });
      callbacks.current.onPresence(out);
    };
    awareness.on("change", people);
    people();

    const edited = () => callbacks.current.onEdited(meta.get("edited") ?? null);
    meta.observe(edited);
    edited();

    // Say who typed last, at most every few seconds.
    let stamped = 0;
    const stamp = (_: Y.YTextEvent, tr: Y.Transaction) => {
      if (!tr.local || Date.now() - stamped < 4000) return;
      stamped = Date.now();
      const { name, address } = meRef.current;
      meta.set("edited", { name, address, at: stamped });
    };
    ytext.observe(stamp);

    const shadow = host.shadowRoot ?? host.attachShadow({ mode: "open" });
    const undo = new Y.UndoManager(ytext);
    const view = new EditorView({
      root: shadow,
      parent: shadow,
      state: EditorState.create({
        doc: ytext.toString(),
        extensions: [
          lookRef.current ?? proseSurface(),
          placeholder(placeholderText),
          keymap.of([...yUndoManagerKeymap, ...defaultKeymap, indentWithTab]),
          editable.current.of([EditorView.editable.of(!readOnly), EditorState.readOnly.of(readOnly)]),
          EditorView.contentAttributes.of({ "aria-label": label, "aria-multiline": "true" }),
          // Sync and undo from y-codemirror.next; the cursors are ours.
          yCollab(ytext, null, { undoManager: undo }),
          remoteCursors(ytext, awareness),
          ...(extra.current ?? []),
        ],
      }),
    });
    viewRef.current = view;
    host.dataset["ready"] = "";

    return () => {
      ytext.unobserve(stamp);
      meta.unobserve(edited);
      awareness.off("change", people);
      unfollow();
      view.destroy();
      viewRef.current = null;
      awarenessRef.current = null;
      delete host.dataset["ready"];
    };
  }, [room, label, placeholderText]);

  // A profile read after the editor opened: the others see the new colour
  // and picture at once.
  React.useEffect(() => {
    awarenessRef.current?.setLocalStateField("user", me);
  }, [me]);

  React.useEffect(() => {
    viewRef.current?.dispatch({
      effects: editable.current.reconfigure([
        EditorView.editable.of(!readOnly),
        EditorState.readOnly.of(readOnly),
      ]),
    });
  }, [readOnly]);

  return (
    <div
      ref={hostRef}
      data-testid="collab-editor"
      className={cn("min-h-[60dvh] rounded-card border border-line bg-surface shadow-card", className)}
    />
  );
}
