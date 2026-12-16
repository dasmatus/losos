import * as React from "react";
import { Button } from "@/components/ui/button";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Textarea } from "@/components/ui/textarea";
import { useMe } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { canHandTo, chatWithHref } from "@/lib/intents";
import { MessageSquare, Send } from "@keyline-icons/react";
import { DeskCard, DeskEmpty, DeskLoading } from "./desk-card";
import { useLoaded } from "./load";

interface Person {
  userId: string;
  displayName: string;
}

/* A message to someone on this box, written here. Chat keeps every
 * message end-to-end encrypted in the browser, so Send opens the direct
 * chat with the text, and Chat sends it from there (`?with=…&text=…`). */
export function QuickMessage() {
  const t = useT();
  const me = useMe();
  const people = useLoaded(canHandTo("chat"), everyone, me?.name ?? null);
  const [to, setTo] = React.useState("");
  const [text, setText] = React.useState("");
  if (people.state === "absent") return null;
  const others = people.state === "ready" ? people.value.filter((p) => !p.userId.startsWith(`@${me?.name ?? ""}:`)) : [];
  const chosen = to === "" ? (others[0]?.userId ?? "") : to;
  const send = (event: React.FormEvent): void => {
    event.preventDefault();
    if (chosen === "" || text.trim() === "") return;
    window.location.assign(chatWithHref(chosen, { text: text.trim() }));
  };
  return (
    <DeskCard id="message" icon={MessageSquare} title={t("home.desk.message.title")} about={t("home.desk.message.about")} more="/chat/">
      {people.state === "loading" ? (
        <DeskLoading />
      ) : others.length === 0 ? (
        me?.admin === true ? (
          <DeskEmpty text={t("home.desk.message.nobody")} action={t("home.desk.message.invite")} href="/settings/users" />
        ) : (
          <DeskEmpty text={t("home.desk.message.nobody")} />
        )
      ) : (
        <form onSubmit={send} className="flex flex-1 flex-col gap-2 px-3 py-1">
          <label className="sr-only" htmlFor="quick-message-to">
            {t("home.desk.message.to")}
          </label>
          <NativeSelect id="quick-message-to" className="w-full" value={chosen} onChange={(e) => setTo(e.target.value)}>
            {others.map((person) => (
              <NativeSelectOption key={person.userId} value={person.userId}>
                {person.displayName}
              </NativeSelectOption>
            ))}
          </NativeSelect>
          <Textarea
            aria-label={t("home.desk.message.text")}
            placeholder={t("home.desk.message.placeholder")}
            value={text}
            maxLength={4000}
            onChange={(e) => setText(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) send(e);
            }}
          />
          <Button type="submit" className="self-end" disabled={text.trim() === ""}>
            <KeylineIcon icon={Send} size={16} aria-hidden="true" />
            {t("home.desk.message.send")}
          </Button>
        </form>
      )}
    </DeskCard>
  );
}

/** Everyone Chat can reach on this box (GET /api/chat/people). */
async function everyone(signal: AbortSignal): Promise<Person[]> {
  const res = await fetch("/api/chat/people", { credentials: "same-origin", headers: { Accept: "application/json" }, signal });
  if (!res.ok) throw new Error(String(res.status));
  const body = (await res.json()) as { people?: Person[] };
  return Array.isArray(body.people) ? body.people : [];
}
