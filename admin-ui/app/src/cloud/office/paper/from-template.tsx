/* /cloud/office/new?template=<id>: a new document from a template. The
 * document lands beside the template, named after it, names it with
 * `template:` in its front matter (so the look follows the template when
 * it changes), and starts with the template's text to fill in. Then it
 * opens in the editor in place of this page. */

import * as React from "react";
import { useNavigate, useSearchParams } from "react-router-dom";
import { Spinner } from "@/components/ui/spinner";
import { useT } from "@/lib/i18n-react";
import { cloud, isAbort, parentOf } from "../../api";
import { createFree } from "./new";
import { fromTemplate } from "./template-source";

async function make(id: number, signal: AbortSignal): Promise<number> {
  const template = await cloud.byId(id, signal);
  const res = await fetch(`/cloud/api/office/template/${id}`, { credentials: "same-origin", signal });
  if (!res.ok) throw new Error(`template ${res.status}`);
  const stem = template.name.replace(/\.tmpltx?$/i, "");
  const entry = await createFree(parentOf(template.path), stem, "paperx", fromTemplate(await res.text(), template.path));
  return entry.id;
}

export function FromTemplate() {
  const t = useT();
  const navigate = useNavigate();
  const [params] = useSearchParams();
  const id = Number(params.get("template"));
  const [failed, setFailed] = React.useState(false);
  React.useEffect(() => {
    if (!Number.isSafeInteger(id)) {
      setFailed(true);
      return;
    }
    const ac = new AbortController();
    make(id, ac.signal).then(
      (made) => navigate(`/office/${made}`, { replace: true }),
      (err: unknown) => {
        if (!isAbort(err)) setFailed(true);
      },
    );
    return () => ac.abort();
  }, [id, navigate]);
  return (
    <div className="flex h-full items-center justify-center" data-testid="paper-from-template">
      {failed ? <p className="text-[13px]">{t("paper.fromTemplateFailed")}</p> : <Spinner size={28} label={t("office.openingPlain")} />}
    </div>
  );
}
