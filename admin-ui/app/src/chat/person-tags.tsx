/* Tags for a person, from LosOS Chat: a word like "Family" or "Work" the
 * person makes up themselves, saved in that person's LosOS Contacts card
 * (backend/src/cloud/contacts.rs, `CATEGORIES`). Chat's "Message someone"
 * picker opens this, so a tag can be made where the person is picked
 * without leaving the conversation list. A person who is not a contact yet
 * is added to the book with the tag. Only the owner of the book sees it. */

import * as React from "react";
import { Add01Icon, Cancel01Icon } from "@hugeicons/core-free-icons";
import { HugeiconsIcon } from "@hugeicons/react";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Spinner } from "@/components/ui/spinner";
import { getContact, saveContact, setContactTags, type Contact } from "@/lib/api";
import { useT } from "@/lib/i18n-react";

/** Someone a chat picker offers, and their contact when they have one. */
export interface TagPerson {
  userId: string;
  displayName?: string;
  contactId?: string;
}

function localpart(userId: string): string {
  return userId.replace(/^@/, "").split(":")[0] ?? userId;
}

export function TagPersonDialog({
  person,
  onClose,
  onSaved,
}: {
  person: TagPerson;
  onClose: () => void;
  onSaved: (saved: Contact) => void;
}) {
  const t = useT();
  const name = person.displayName?.trim() || localpart(person.userId);
  const [contact, setContact] = React.useState<Contact | null>(null);
  const [tags, setTags] = React.useState<string[]>([]);
  const [text, setText] = React.useState("");
  const [loading, setLoading] = React.useState(true);
  const [busy, setBusy] = React.useState(false);
  const [problem, setProblem] = React.useState<string | null>(null);

  React.useEffect(() => {
    let live = true;
    setLoading(true);
    setProblem(null);
    if (person.contactId === undefined) {
      setContact(null);
      setTags([]);
      setLoading(false);
      return () => {
        live = false;
      };
    }
    getContact(person.contactId)
      .then((found) => {
        if (!live) return;
        setContact(found);
        setTags(found.tags ?? []);
      })
      .catch((error: unknown) => {
        if (live) setProblem(error instanceof Error ? error.message : String(error));
      })
      .finally(() => {
        if (live) setLoading(false);
      });
    return () => {
      live = false;
    };
  }, [person.contactId]);

  const add = () => {
    const tag = text.trim().replace(/\s+/g, " ");
    if (tag === "" || tags.some((existing) => existing.toLowerCase() === tag.toLowerCase())) return;
    setTags((current) => [...current, tag]);
    setText("");
  };

  const save = async () => {
    setBusy(true);
    setProblem(null);
    try {
      const saved =
        contact !== null
          ? await setContactTags(contact.id, tags)
          : await saveContact(null, { name, matrix: person.userId, tags });
      onSaved(saved);
    } catch (error) {
      setProblem(error instanceof Error ? error.message : String(error));
      setBusy(false);
    }
  };

  return (
    <Dialog open onOpenChange={(next) => !next && !busy && onClose()} labelledBy="chat-person-tags">
      <DialogHeader>
        <DialogTitle id="chat-person-tags">{t("chat.tags.title", { name })}</DialogTitle>
        <DialogDescription>
          {contact !== null ? t("chat.tags.lead") : t("chat.tags.newContact", { name })}
        </DialogDescription>
      </DialogHeader>
      <DialogBody className="flex flex-col gap-3">
        {loading ? (
          <div className="grid place-items-center py-6">
            <Spinner size={16} />
          </div>
        ) : (
          <>
            {tags.length > 0 && (
              <div className="flex flex-wrap gap-1.5">
                {tags.map((tag) => (
                  <Badge key={tag} variant="secondary" className="gap-1 pr-1">
                    {tag}
                    <button
                      type="button"
                      aria-label={t("chat.tags.remove", { tag })}
                      className="rounded-full p-0.5 text-muted hover:bg-sunk hover:text-ink"
                      onClick={() => setTags((current) => current.filter((existing) => existing !== tag))}
                    >
                      <HugeiconsIcon icon={Cancel01Icon} size={12} strokeWidth={1.5} aria-hidden="true" />
                    </button>
                  </Badge>
                ))}
              </div>
            )}
            <div className="flex items-center gap-2">
              <Input
                value={text}
                onChange={(event) => setText(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === "Enter") {
                    event.preventDefault();
                    add();
                  }
                }}
                placeholder={t("chat.tags.placeholder")}
                aria-label={t("chat.tags.placeholder")}
                maxLength={64}
                autoFocus
                className="min-w-0 flex-1"
              />
              <Button type="button" variant="secondary" onClick={add} disabled={text.trim() === ""}>
                <HugeiconsIcon icon={Add01Icon} size={14} strokeWidth={1.5} aria-hidden="true" />
                {t("chat.tags.add")}
              </Button>
            </div>
            {problem !== null && (
              <Alert variant="crit" role="alert">
                <AlertDescription>{problem}</AlertDescription>
              </Alert>
            )}
          </>
        )}
      </DialogBody>
      <DialogFooter>
        <Button type="button" variant="ghost" onClick={onClose} disabled={busy}>
          {t("chat.dialog.cancel")}
        </Button>
        <Button
          type="button"
          onClick={() => void save()}
          disabled={busy || loading || (contact === null && tags.length === 0)}
        >
          {busy && <Spinner size={14} />}
          {t("chat.tags.save")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
