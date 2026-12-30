/* Publish: a document goes out as a post on its writer's blog or as a new
 * topic in the box's forum (backend/src/forum/graph/).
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
import { Label } from "@/components/ui/label";
import { publishArticle } from "@/graph/forum/blog";
import { categories as askCategories, startTopic } from "@/graph/forum/forum";
import type { Category } from "@/graph/forum/forum-types";
import { ApiError } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { toMdx } from "@/mdx/to-mdx";
import { Send } from "@keyline-icons/react";

type Where = "blog" | "forum";

/** The text a post carries, and the title it starts with. */
export function postOf(text: string, fallback: string): { title: string; body: string } {
  const body = text.replace(/^---\n[^]*?\n---\n+/, "");
  const first = /^# (.+)\n+/.exec(body);
  return first === null ? { title: fallback, body } : { title: first[1]!.trim(), body: body.slice(first[0].length) };
}

/** Publishes to `where` and answers where the post is read. */
async function published(where: Where, title: string, summary: string, category: string, body: string): Promise<string> {
  if (where === "blog") return (await publishArticle({ input: { title, summary, body } })).url;
  return `/forum/t/${(await startTopic({ input: { category, title, body } })).id}`;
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
      void askCategories()
        .then((all) => {
          const list = all.filter((c) => c.kind === "topics" && c.slug !== "blog-comments");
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
      const url = await published(where, title, summary, category, body);
      setWhere(null);
      toast.done(t(where === "blog" ? "paper.publish.onBlog" : "paper.publish.onForum"), title, {
        action: { kind: "open", href: url, newTab: true },
      });
    } catch (err) {
      const signedOut = err instanceof ApiError && err.status === 401;
      const why = err instanceof Error ? err.message : String(err);
      setProblem(signedOut ? t("paper.publish.signedOut") : `${t("paper.publish.failed")}: ${why}`);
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
          <Label className="flex flex-col items-stretch gap-1.5">
            {t("paper.publish.title")}
            <Input value={title} onChange={(e) => setTitle(e.target.value)} data-field="title" />
          </Label>
          {where === "blog" && (
            <Label className="flex flex-col items-stretch gap-1.5">
              {t("paper.publish.summary")}
              <Textarea rows={2} value={summary} onChange={(e) => setSummary(e.target.value)} data-field="summary" />
            </Label>
          )}
          {where === "forum" && categories !== null && (
            <Label className="flex flex-col items-stretch gap-1.5">
              {t("paper.publish.category")}
              <NativeSelect value={category} onChange={(e) => setCategory(e.target.value)} data-field="category">
                {categories.map((c) => (
                  <NativeSelectOption key={c.slug} value={c.slug}>
                    {c.name}
                  </NativeSelectOption>
                ))}
              </NativeSelect>
            </Label>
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
