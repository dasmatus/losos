import * as React from "react";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Spinner } from "@/components/ui/spinner";
import { useT } from "@/lib/i18n-react";
import { OfficeErrorDialog } from "./error-dialog";
import { htmlToMdx } from "./html-to-mdx";
import { loadMdx, parseMdx } from "@/mdx/wasm";
import { OfficeFailure, type OfficeError, type OpenImport, type OpenResponse } from "./api";
import { KeylineIcon } from "@/lib/icon";
import { ArrowLeft, FileArrowDown } from "@keyline-icons/react";
import { Hint } from "@/components/hint";

interface PreparedOffice {
  html?: string;
  name?: string;
  target?: string;
}

interface CreatedOffice {
  id?: string;
  name?: string;
}

type ReadyInfo = OpenImport | { kind: "view" | "native"; fileId: string; name: string; extension: string };

function failureOf(res: Response, fallback: OfficeError = "other"): Promise<OfficeFailure> {
  return res
    .json()
    .then((body: { error?: string; extension?: string }) => {
      if (res.status === 401) return new OfficeFailure("signedOut");
      if (res.status === 404 || body.error === "notFound") return new OfficeFailure("notFound");
      if (res.status === 422) return new OfficeFailure("unsupported", body.extension ?? "");
      if (res.status === 502 || res.status === 503) return new OfficeFailure("starting");
      if (res.status === 413) return new OfficeFailure("tooLarge", "", body.error ?? "");
      if (res.status === 400) return new OfficeFailure("badFile", "", body.error ?? "");
      return new OfficeFailure(fallback, "", body.error ?? "");
    })
    .catch(() => {
      if (res.status === 401) return new OfficeFailure("signedOut");
      if (res.status === 404) return new OfficeFailure("notFound");
      if (res.status === 502 || res.status === 503) return new OfficeFailure("starting");
      if (res.status === 413) return new OfficeFailure("tooLarge");
      return new OfficeFailure(fallback);
    });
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
  if (!prepareRes.ok) throw await failureOf(prepareRes);
  const prepared = (await prepareRes.json()) as PreparedOffice;
  if (typeof prepared.html !== "string") throw new OfficeFailure("other");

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
  if (!createRes.ok) throw await failureOf(createRes);
  const created = (await createRes.json()) as CreatedOffice;
  if (!created.id) throw new OfficeFailure("other");
  return created;
}

function suggestedName(name: string, target: string | null | undefined): string {
  const stem = name.replace(/\.[^.]+$/, "") || name;
  const ext = target === "slides" ? "slides" : "paper";
  return `${stem}.${ext}`;
}

function asFailure(e: unknown): OfficeFailure {
  return e instanceof OfficeFailure ? e : new OfficeFailure("other");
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
    | { kind: "failed"; error: OfficeFailure; info?: ReadyInfo; raw?: string }
    | { kind: "ready"; info: ReadyInfo }
    | { kind: "importing"; info: OpenImport }
    | { kind: "done"; name: string }
  >({ kind: "loading" });

  React.useEffect(() => {
    let live = true;
    load().then(
      (r) => {
        if (!live) return;
        if (r.kind === "import" || r.kind === "view" || r.kind === "native") {
          setState({ kind: "ready", info: r });
        } else {
          setState({ kind: "failed", error: new OfficeFailure("unsupported") });
        }
      },
      (e) => {
        if (live) setState({ kind: "failed", error: asFailure(e), raw: e instanceof Error ? e.message : String(e) });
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
      setState({ kind: "failed", error: asFailure(e), info, raw: e instanceof Error ? e.message : String(e) });
    }
  }

  return (
    <div className="flex h-full min-h-0 flex-col bg-ground text-ink">
      <header className="flex h-12 shrink-0 items-center gap-2 border-b border-hair bg-surface px-2 sm:px-3">
        <Button variant="ghost" size="sm" onClick={onClose}>
          <KeylineIcon icon={ArrowLeft} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <span>{t("office.back")}</span>
        </Button>
      </header>
      <div className="flex flex-1 items-center justify-center p-6">
        {state.kind === "loading" && <Spinner size={28} label={t("office.openingPlain")} />}
        {state.kind === "importing" && <Spinner size={28} label={t("office.openingPlain")} />}
        {state.kind === "failed" && (
          <OfficeErrorDialog
            error={state.error}
            name={state.info?.name}
            raw={state.raw}
            onRetry={state.info?.kind === "import" ? () => void doImport(state.info as OpenImport) : undefined}
            onBack={onClose}
          />
        )}
        {state.kind === "done" && (
          <Card className="max-w-lg p-6">
            <p className="text-sm">{t("office.import.done", { name: state.name })}</p>
            <Button className="mt-4" variant="secondary" onClick={onClose}>
              {t("office.back")}
            </Button>
          </Card>
        )}
        {state.kind === "ready" && state.info.kind === "import" && (
          <Card className="max-w-lg p-6">
            <div className="flex items-start gap-3">
              <KeylineIcon icon={FileArrowDown} size={22} strokeWidth={1.5} className="mt-0.5 text-muted" aria-hidden="true" />
              <div>
                <Hint text={t("office.import.body", { ext: state.info.extension })}>
                  <h2 className="font-medium">{state.info.name}</h2>
                </Hint>
                <div className="mt-4 flex gap-2">
                  <Button onClick={() => void doImport(state.info as OpenImport)}>{t("office.import.cta")}</Button>
                  <Button variant="secondary" onClick={onClose}>
                    {t("office.back")}
                  </Button>
                </div>
              </div>
            </div>
          </Card>
        )}
        {state.kind === "ready" && state.info.kind === "view" && (
          <Card className="max-w-lg p-6">
            <h2 className="font-medium">{state.info.name}</h2>
            <p className="mt-1 text-sm text-muted">{t("office.import.viewOnly")}</p>
            <Button className="mt-4" variant="secondary" onClick={onClose}>
              {t("office.back")}
            </Button>
          </Card>
        )}
        {state.kind === "ready" && state.info.kind === "native" && (
          <Card className="max-w-lg p-6">
            <h2 className="font-medium">{state.info.name}</h2>
            <p className="mt-1 text-sm text-muted">{t("office.import.native")}</p>
            <Button className="mt-4" variant="secondary" onClick={onClose}>
              {t("office.back")}
            </Button>
          </Card>
        )}
      </div>
    </div>
  );
}
