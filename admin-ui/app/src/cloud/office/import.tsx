import * as React from "react";
import { HugeiconsIcon } from "@hugeicons/react";
import { ArrowLeft01Icon, FileImportIcon } from "@hugeicons/core-free-icons";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Spinner } from "@/components/ui/spinner";
import { useT } from "@/lib/i18n-react";
import { htmlToMdx } from "./html-to-mdx";
import { loadMdx, parseMdx } from "@/mdx/wasm";
import { OfficeFailure, type OpenImport, type OpenResponse } from "./api";

interface PreparedOffice {
  html?: string;
  name?: string;
  target?: string;
}

interface CreatedOffice {
  id?: string;
  name?: string;
}

async function responseError(res: Response): Promise<string> {
  let message = `${res.status} ${res.statusText}`;
  try {
    const body = (await res.json()) as { error?: string };
    if (body.error) message = body.error;
  } catch {
    /* not JSON */
  }
  return message;
}

/** Prepare once, convert and validate in this page, then create. Nothing is
 * written until the converted body has passed parseMdx, and a failure at any
 * step is thrown so the caller never shows a fake success. */
async function importPrepared(fileId: string, base?: string): Promise<CreatedOffice> {
  const api = base ?? "/cloud/api/office";

  const prepareRes = await fetch(`${api}/import/prepare`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    credentials: "same-origin",
    body: JSON.stringify({ fileId }),
  });
  if (!prepareRes.ok) throw new Error(`prepare failed: ${await responseError(prepareRes)}`);
  const prepared = (await prepareRes.json()) as PreparedOffice;
  if (typeof prepared.html !== "string") throw new Error("prepare returned no document");

  const converted = htmlToMdx(prepared.html);
  if (converted.problems.length) throw new Error(converted.problems.join("; "));
  if (!converted.body.trim()) throw new Error("the converted document is empty");

  await loadMdx();
  const parsed = parseMdx(converted.body, "mdx");
  if (parsed.problems.length) {
    throw new Error(parsed.problems.map((p) => p.message).join("; "));
  }

  const createRes = await fetch(`${api}/import/create`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    credentials: "same-origin",
    body: JSON.stringify({ fileId, body: converted.body, media: converted.media }),
  });
  if (!createRes.ok) throw new Error(`create failed: ${await responseError(createRes)}`);
  const created = (await createRes.json()) as CreatedOffice;
  if (!created.id) throw new Error("create returned no file id");
  return created;
}

function suggestedName(name: string, target: string | null | undefined): string {
  const stem = name.replace(/\.[^.]+$/, "") || name;
  const ext = target === "slides" ? "slides" : "paper";
  return `${stem}.${ext}`;
}

export function LegacyImportView({
  load,
  onClose,
  onImported,
  apiBase,
}: {
  load: () => Promise<OpenResponse>;
  onClose: () => void;
  onImported?: (id: string) => void;
  apiBase?: string;
}) {
  const t = useT();
  const [state, setState] = React.useState<
    | { kind: "loading" }
    | { kind: "failed"; error: string }
    | { kind: "ready"; info: OpenImport | { kind: "view" | "native"; fileId: string; name: string; extension: string } }
    | { kind: "importing"; info: OpenImport }
    | { kind: "done"; name: string }
  >({ kind: "loading" });

  React.useEffect(() => {
    let live = true;
    load().then(
      (r) => {
        if (!live) return;
        if (r.kind === "import" || r.kind === "view" || r.kind === "native") {
          setState({ kind: "ready", info: r as any });
        } else {
          setState({ kind: "failed", error: new OfficeFailure("unsupported").message });
        }
      },
      (e) => {
        if (live) {
          setState({ kind: "failed", error: e instanceof OfficeFailure ? e.message : String(e) });
        }
      },
    );
    return () => {
      live = false;
    };
  }, [load]);

  async function doImport(info: OpenImport) {
    setState({ kind: "importing", info });
    try {
      const out = await importPrepared(info.fileId, apiBase);
      if (onImported) onImported(out.id ?? "");
      setState({ kind: "done", name: out.name ?? suggestedName(info.name, info.importTarget) });
    } catch (e) {
      setState({ kind: "failed", error: e instanceof Error ? e.message : String(e) });
    }
  }

  return (
    <div className="flex h-full min-h-0 flex-col bg-ground text-ink">
      <header className="flex h-12 shrink-0 items-center gap-2 border-b border-hair bg-surface px-2 sm:px-3">
        <Button variant="ghost" size="sm" onClick={onClose}>
          <HugeiconsIcon icon={ArrowLeft01Icon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <span>{t("office.back")}</span>
        </Button>
      </header>
      <div className="flex flex-1 items-center justify-center p-6">
        {state.kind === "loading" && <Spinner size={28} label={t("office.openingPlain")} />}
        {state.kind === "importing" && <Spinner size={28} label={t("office.openingPlain")} />}
        {state.kind === "failed" && (
          <Alert variant="crit"><AlertDescription>{state.error}</AlertDescription></Alert>
        )}
        {state.kind === "done" && (
          <Card className="max-w-lg p-6">
            <p className="text-sm">{t("office.back")}: {state.name}</p>
            <Button className="mt-4" variant="secondary" onClick={onClose}>{t("office.back")}</Button>
          </Card>
        )}
        {state.kind === "ready" && state.info.kind === "import" && (
          <Card className="max-w-lg p-6">
            <div className="flex items-start gap-3">
              <HugeiconsIcon icon={FileImportIcon} size={22} strokeWidth={1.5} className="mt-0.5 text-muted" aria-hidden="true" />
              <div>
                <h2 className="font-medium">{state.info.name}</h2>
                <p className="mt-1 text-sm text-muted">
                  {t("office.error.unsupported", { ext: state.info.extension })} Import it into LosOS Office to edit it as a native document. The original file stays unchanged.
                </p>
                <div className="mt-4 flex gap-2">
                  <Button onClick={() => doImport(state.info as OpenImport)}>Import to LosOS Office</Button>
                  <Button variant="secondary" onClick={onClose}>{t("office.back")}</Button>
                </div>
              </div>
            </div>
          </Card>
        )}
        {state.kind === "ready" && state.info.kind === "view" && (
          <Card className="max-w-lg p-6"><p className="text-sm text-muted">{state.info.name}: view-only in Office is not available yet. Use the file viewer or download.</p><Button className="mt-4" variant="secondary" onClick={onClose}>{t("office.back")}</Button></Card>
        )}
        {state.kind === "ready" && state.info.kind === "native" && (
          <Card className="max-w-lg p-6"><p className="text-sm text-muted">Open this native file from LosOS Cloud.</p><Button className="mt-4" variant="secondary" onClick={onClose}>{t("office.back")}</Button></Card>
        )}
      </div>
    </div>
  );
}
