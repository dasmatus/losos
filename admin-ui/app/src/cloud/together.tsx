/* LosOS Cloud's files, handed to the other apps from the right-click menu:
 * send them by mail or in chat, ask the box's AI about one, or make an
 * issue about it in LosOS Repos's tracker.
 *
 * Each item is there only while the app it leads to is live for the
 * person: Mail and Chat exist on the shared side alone (GET /api/me's
 * `shared`), and the AI only when the box's model answers. A link into an
 * app the box does not run could only fail, so it is left out, not greyed.
 *
 * Words picked in a document or a note travel the same way, from the bar
 * over the selection (cloud/quick-text.tsx).
 *
 * The menu is built by plain functions (lib/context-menu.ts), so the AI's
 * dialog and the router live in <CloudTogether>, mounted once in the app,
 * and the menu items ask it. */

import * as React from "react";

import { AskAiDialog, assistantReady } from "@/components/ask-ai";
import { loadMe, type AssistantSource } from "@/lib/api";
import { readCloudText, textual } from "@/lib/cloud-files";
import { addMenuItems } from "@/lib/context-menu";
import { addQuickActions } from "@/lib/quick-actions";
import { t } from "@/lib/i18n";
import { useSiteGo } from "@/lib/site";
import { canHandTo, canMakeIssue, chatShareHref, composeMailHref, issueTitleFrom, newIssueHref, openFileHref, quotedFrom } from "@/lib/intents";
import type { Entry } from "./api";
import { CirclePlus, Mail, Message, WandSparkles } from "@keyline-icons/react";

/** What the AI reads of one file, in characters. One more is sent, so the
 *  plugin, which keeps 9000, can say the rest was cut. */
const READ_CHARS = 9000;
/** Text files past this are not offered to the AI at all. */
const READ_BYTES = 4 * 1024 * 1024;

let aiReady = false;
let askAbout: ((entry: Entry) => void) | null = null;
let goTo: ((href: string) => void) | null = null;

addMenuItems("cloud.entry", (entries) => {
  const files = entries.filter((e) => !e.dir);
  // Folders do not travel by mail or chat; a mixed pick offers neither.
  const sendable = files.length > 0 && files.length === entries.length;
  const paths = files.map((e) => e.path);
  const one = entries.length === 1 ? files[0] : undefined;
  return [
    {
      id: "send-mail",
      label: t("together.send.mail"),
      icon: Mail,
      hidden: !sendable || !canHandTo("mail"),
      onSelect: () => goTo?.(composeMailHref({ attach: paths })),
    },
    {
      id: "send-chat",
      label: t("together.send.chat"),
      icon: Message,
      hidden: !sendable || !canHandTo("chat"),
      onSelect: () => window.location.assign(chatShareHref({ attach: paths })),
    },
    {
      id: "ask-ai",
      label: t("together.ai.askAbout"),
      icon: WandSparkles,
      hidden: one === undefined || !aiReady || askAbout === null || one.size > READ_BYTES || !textual(one.name, one.mime),
      onSelect: () => one !== undefined && askAbout?.(one),
    },
    {
      id: "make-issue",
      label: t("together.issue.make"),
      icon: CirclePlus,
      hidden: one === undefined || !canMakeIssue(),
      onSelect: () => {
        if (one === undefined) return;
        window.open(
          newIssueHref({ title: one.name, body: t("together.issue.about", { file: `[${one.name.replace(/[[\]]/g, "")}](${openFileHref(one.id)})` }) }),
          "_blank",
          "noopener",
        );
      },
    },
  ];
});

// Words picked in a document or a note go to Mail, Chat or a new issue in
// a new tab, so the document stays open where it was.
addQuickActions("text.selection", ({ text, path }) => [
  {
    id: "send-mail",
    label: t("together.send.mail"),
    icon: Mail,
    hidden: !canHandTo("mail"),
    onSelect: () => window.open(composeMailHref({ body: text }), "_blank", "noopener"),
  },
  {
    id: "send-chat",
    label: t("together.send.chat"),
    icon: Message,
    hidden: !canHandTo("chat"),
    onSelect: () => window.open(chatShareHref({ text }), "_blank", "noopener"),
  },
  {
    id: "make-issue",
    label: t("together.issue.make"),
    icon: CirclePlus,
    hidden: !canMakeIssue(),
    onSelect: () =>
      window.open(
        newIssueHref({
          title: issueTitleFrom(text),
          body: path === undefined ? quotedFrom(text, "") : quotedFrom(text, t("together.issue.fromFile", { path })),
        }),
        "_blank",
        "noopener",
      ),
  },
]);

/** Mounted once on Cloud's page: learns what this box runs for the person
 *  and draws the AI's dialog when a file's menu asks for it. */
export function CloudTogether() {
  const [entry, setEntry] = React.useState<Entry | null>(null);
  const go = useSiteGo();

  React.useEffect(() => {
    goTo = go;
    return () => {
      goTo = null;
    };
  }, [go]);

  React.useEffect(() => {
    // `shared` decides the Mail and Chat items; nothing else here needs it.
    void loadMe().catch(() => null);
    void assistantReady("cloud").then((yes) => {
      aiReady = yes;
    });
    askAbout = setEntry;
    return () => {
      askAbout = null;
    };
  }, []);

  const sources = React.useCallback(async (): Promise<AssistantSource[]> => {
    if (entry === null) return [];
    return [{ title: entry.name, text: (await readCloudText(entry, READ_CHARS + 1)) ?? "" }];
  }, [entry]);

  if (entry === null) return null;
  return <AskAiDialog open onOpenChange={(open) => !open && setEntry(null)} sources={sources} context="cloud" />;
}
