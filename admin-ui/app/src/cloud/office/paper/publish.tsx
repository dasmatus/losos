/* Publish: a document goes out as a post on its writer's blog or as a new
 * topic in the box's forum (backend/src/forum/server/publish.rs and api.rs).
 * What goes is the document's own MDX without its front matter, and
 * without its first heading when that heading is the post's title, since
 * the blog and the forum print the title above the text themselves.
 * Review comments stay in the document: their marks are taken off. */

import * as React from "react";
import type { EditorView } from "prosemirror-view";
import { Alert } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Textarea } from "@/components/ui/textarea";
import { toast } from "@/components/ui/toast";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { toMdx } from "@/mdx/to-mdx";
import { Send } from "@keyline-icons/react";

type Where = "blog" | "forum";
type Category = { slug: string; name: string; kind: string };

/** The text a post carries, and the title it starts with. */
export function postOf(text: string, fallback: string): { title: string; body: string } {
  const body = text.replace(/^---\n[^]*?\n---\n+/, "");
  const first = /^# (.+)\n+/.exec(body);
  return first === null ? { title: fallback, body } : { title: first[1]!.trim(), body: body.slice(first[0].length) };
}

async function send(path: string, body: unknown): Promise<Record<string, unknown>> {
  const res = await fetch(path, {
    method: "POST",
    credentials: "same-origin",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  const data = (await res.json().catch(() => ({}))) as Record<string, unknown>;
  if (!res.ok) throw new Error(typeof data["error"] === "string" ? data["error"] : `${res.status} ${res.statusText}`);
  return data;
}

export function PublishMenu({ view, name, disabled }: { view: EditorView | null; name: string; disabled: boolean }) {
  const t = useT();
  const id = React.useId();
  const [where, setWhere] = React.useState<Where | null>(null);
  const [title, setTitle] = React.useState("");
  const [summary, setSummary] = React.useState("");
  const [categories, setCategories] = React.useState<Category[] | null>(null);
  const [category, setCategory] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const [problem, setProblem] = React.useState<string | null>(null);

  const open = (to: Where) => {
    if (view === null) return;
    setTitle(postOf(toMdx(view.state.doc), name).title);
    setSummary("");
    setProblem(null);
    setWhere(to);
    if (to === "forum" && categories === null) {
      void fetch("/api/forum/categories", { credentials: "same-origin" })
        .then((r) => (r.ok ? (r.json() as Promise<{ categories?: Category[] }>) : Promise.reject(new Error(String(r.status)))))
        .then((d) => {
          const list = (d.categories ?? []).filter((c) => c.kind === "topics" && c.slug !== "blog-comments");
          setCategories(list);
          setCategory((c) => c || (list[0]?.slug ?? ""));
        })
        .catch(() => setProblem(t("paper.publish.noForum")));
    }
  };

  const publish = async () => {
    if (view === null || where === null) return;
    const { doc, schema } = view.state;
    const { body } = postOf(toMdx(view.state.tr.removeMark(0, doc.content.size, schema.marks["comment"]).doc), name);
    setBusy(true);
    setProblem(null);
    try {
      const answer =
        where === "blog"
          ? await send("/api/forum/articles", { title, summary, body })
          : await send("/api/forum/topics", { category, title, body });
      const topic = answer["topic"] as { id?: number } | undefined;
      const url = where === "blog" ? String(answer["url"]) : `/forum/t/${topic?.id ?? ""}`;
      setWhere(null);
      toast.done(t(where === "blog" ? "paper.publish.onBlog" : "paper.publish.onForum"), title, {
        action: { label: t("paper.publish.open"), onClick: () => window.open(url, "_blank", "noopener") },
      });
    } catch (err) {
      setProblem(`${t("paper.publish.failed")}: ${err instanceof Error ? err.message : String(err)}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger render={<Button variant="ghost" size="sm" disabled={disabled || view === null} data-action="publish" />}>
          <KeylineIcon icon={Send} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <span className="max-sm:sr-only">{t("paper.publish")}</span>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end">
          <DropdownMenuItem data-publish="blog" onClick={() => open("blog")}>{t("paper.publish.blog")}</DropdownMenuItem>
          <DropdownMenuItem data-publish="forum" onClick={() => open("forum")}>{t("paper.publish.forum")}</DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
      <Dialog open={where !== null} onOpenChange={(o) => !o && setWhere(null)} labelledBy={`${id}-title`} data-testid="paper-publish">
        <DialogHeader>
          <DialogTitle id={`${id}-title`}>{t(where === "forum" ? "paper.publish.forum" : "paper.publish.blog")}</DialogTitle>
        </DialogHeader>
        <DialogBody className="flex flex-col gap-3 text-[13px]">
          <label className="flex flex-col gap-1">
            <span>{t("paper.publish.title")}</span>
            <Input value={title} onChange={(e) => setTitle(e.target.value)} data-field="title" />
          </label>
          {where === "blog" && (
            <label className="flex flex-col gap-1">
              <span>{t("paper.publish.summary")}</span>
              <Textarea rows={2} value={summary} onChange={(e) => setSummary(e.target.value)} data-field="summary" />
            </label>
          )}
          {where === "forum" && categories !== null && (
            <label className="flex flex-col gap-1">
              <span>{t("paper.publish.category")}</span>
              <NativeSelect value={category} onChange={(e) => setCategory(e.target.value)} data-field="category">
                {categories.map((c) => (
                  <NativeSelectOption key={c.slug} value={c.slug}>
                    {c.name}
                  </NativeSelectOption>
                ))}
              </NativeSelect>
            </label>
          )}
          {problem !== null && <Alert variant="crit" role="alert">{problem}</Alert>}
        </DialogBody>
        <DialogFooter>
          <Button variant="secondary" onClick={() => setWhere(null)}>
            {t("cloud.cancel")}
          </Button>
          <Button onClick={() => void publish()} disabled={busy || title.trim() === "" || (where === "forum" && category === "")} data-action="publishNow">
            {t("paper.publish.now")}
          </Button>
        </DialogFooter>
      </Dialog>
    </>
  );
}
