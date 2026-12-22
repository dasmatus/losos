import * as React from "react";
import { Button } from "@/components/ui/button";
import { Field, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { useT } from "@/lib/i18n-react";
import { Quote } from "@keyline-icons/react";
import { most, type OwnWords } from "./api";
import { ShowcaseCard, type Arranging } from "./showcase";

function WordsForm({ words, busy, save }: { words: OwnWords; busy: boolean; save: (next: OwnWords) => Promise<boolean> }) {
  const t = useT();
  const ids = { title: React.useId(), body: React.useId() };
  const [title, setTitle] = React.useState(words.title);
  const [body, setBody] = React.useState(words.body);
  const changed = title.trim() !== words.title || body.trim() !== words.body;
  return (
    <form
      className="flex flex-col gap-3 p-4"
      onSubmit={(event) => {
        event.preventDefault();
        void save({ title: title.trim(), body: body.trim() });
      }}
    >
      <Field>
        <FieldLabel htmlFor={ids.title}>{t("profile.page.words.heading")}</FieldLabel>
        <Input id={ids.title} data-testid="words-title" value={title} maxLength={most.title} placeholder={t("profile.page.words")} onChange={(event) => setTitle(event.target.value)} />
      </Field>
      <Field>
        <FieldLabel htmlFor={ids.body}>{t("profile.page.words.body")}</FieldLabel>
        <Textarea id={ids.body} data-testid="words-body" value={body} maxLength={most.words} rows={5} onChange={(event) => setBody(event.target.value)} />
      </Field>
      <Button type="submit" size="sm" className="self-end" disabled={busy || !changed} data-testid="words-save">
        {t("profile.page.save")}
      </Button>
    </form>
  );
}

/** A box for whatever they want to say, under a title of their own. */
export function Words({
  words,
  arranging,
  save,
}: {
  words: OwnWords;
  arranging: Arranging | undefined;
  save: (next: OwnWords) => Promise<boolean>;
}) {
  const t = useT();
  return (
    <ShowcaseCard id="words" icon={Quote} title={words.title === "" ? t("profile.page.words") : words.title} arranging={arranging}>
      {arranging !== undefined ? (
        <WordsForm words={words} busy={arranging.busy} save={save} />
      ) : (
        <p className="px-4 py-3 text-[14px] leading-relaxed break-words whitespace-pre-line text-ink">{words.body}</p>
      )}
    </ShowcaseCard>
  );
}
