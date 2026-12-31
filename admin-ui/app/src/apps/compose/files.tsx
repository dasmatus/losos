/* The Compose file and the files beside it, one tab each. */

import * as React from "react";
import { CodeEditor } from "@/components/code-editor";
import type { EditorLanguage } from "@/components/code-editor-languages";
import { Button } from "@/components/ui/button";
import { FieldError, Input } from "@/components/ui/input";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { languageOf } from "@/widgets/files";
import { Delete, Plus } from "@keyline-icons/react";
import type { ComposeText } from "./target";

enum Main {
  File = "compose.yaml",
}

function languageFor(path: string): EditorLanguage {
  const name = path.slice(path.lastIndexOf("/") + 1);
  if (/\.ya?ml$/.test(name)) return `yaml:${name}`;
  if (name.endsWith(".sh")) return "shell";
  return languageOf(name);
}

export function ComposeFiles({
  text,
  onChange,
  disabled,
  invalid,
}: {
  text: ComposeText;
  onChange: (next: ComposeText) => void;
  disabled: boolean;
  invalid: boolean;
}) {
  const t = useT();
  const [open, setOpen] = React.useState<string>(Main.File);
  const paths = Object.keys(text.files).sort();
  const shown = paths.includes(open) ? open : Main.File;
  const put = (path: string, content: string): void =>
    onChange({ ...text, files: { ...text.files, [path]: content } });
  const remove = (path: string): void => {
    const { [path]: _gone, ...files } = text.files;
    setOpen(Main.File);
    onChange({ ...text, files });
  };
  return (
    <Tabs value={shown} onValueChange={setOpen}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <TabsList className="flex-wrap">
          <TabsTrigger value={Main.File}>{Main.File}</TabsTrigger>
          {paths.map((path) => (
            <TabsTrigger key={path} value={path}>
              {path}
            </TabsTrigger>
          ))}
        </TabsList>
        <AddFile
          taken={paths}
          disabled={disabled}
          onAdd={(path) => {
            put(path, "");
            setOpen(path);
          }}
        />
      </div>
      <TabsContent value={Main.File}>
        <CodeEditor
          value={text.compose}
          onChange={(compose) => onChange({ ...text, compose })}
          language="yaml:compose.yaml"
          label={t("compose.editorLabel")}
          files={paths}
          disabled={disabled}
          invalid={invalid}
          className="h-[30rem]"
        />
      </TabsContent>
      {paths.map((path) => (
        <TabsContent key={path} value={path} className="flex flex-col items-end gap-2">
          <CodeEditor
            value={text.files[path] ?? ""}
            onChange={(content) => put(path, content)}
            language={languageFor(path)}
            label={path}
            disabled={disabled}
            className="h-[30rem] w-full"
          />
          <Button size="sm" variant="ghost" disabled={disabled} onClick={() => remove(path)}>
            <KeylineIcon icon={Delete} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("compose.file.remove", { path })}
          </Button>
        </TabsContent>
      ))}
    </Tabs>
  );
}

function AddFile({
  taken,
  disabled,
  onAdd,
}: {
  taken: readonly string[];
  disabled: boolean;
  onAdd: (path: string) => void;
}) {
  const t = useT();
  const problemId = React.useId();
  const [path, setPath] = React.useState<string | null>(null);
  const [problem, setProblem] = React.useState<string | null>(null);
  const add = (event: React.FormEvent): void => {
    event.preventDefault();
    const wanted = (path ?? "").trim().replace(/^\.\//, "");
    if (wanted === "") return;
    if (wanted === Main.File || taken.includes(wanted)) {
      setProblem(t("compose.file.taken", { path: wanted }));
      return;
    }
    setPath(null);
    onAdd(wanted);
  };
  if (path === null) {
    return (
      <Button size="sm" variant="ghost" disabled={disabled} onClick={() => setPath("")}>
        <KeylineIcon icon={Plus} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("compose.file.add")}
      </Button>
    );
  }
  return (
    <form className="flex flex-wrap items-center gap-2" onSubmit={add}>
      <Input
        autoFocus
        value={path}
        aria-label={t("compose.file.name")}
        aria-describedby={problemId}
        placeholder="config/settings.json"
        className="w-52"
        onChange={(event) => {
          setPath(event.target.value);
          setProblem(null);
        }}
        onKeyDown={(event) => {
          if (event.key === "Escape") setPath(null);
        }}
      />
      <Button size="sm" type="submit" variant="secondary">
        {t("compose.file.addConfirm")}
      </Button>
      <FieldError id={problemId}>{problem}</FieldError>
    </form>
  );
}
