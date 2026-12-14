import * as React from "react";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { downloadCiArtifact, type CiArtifact, type CiJob } from "@/lib/api";
import { formatBytes } from "@/lib/apps";
import { useT } from "@/lib/i18n-react";

/** Saves a blob under a name through a link the page clicks once. */
function save(blob: Blob, name: string): void {
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  document.body.append(a);
  a.click();
  a.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

/** The files the run's jobs kept, each one a download. Nothing is drawn
 *  for a run that kept none. */
export function Artifacts({ run, artifacts, jobs }: { run: number; artifacts: CiArtifact[]; jobs: CiJob[] }) {
  const t = useT();
  const [failed, setFailed] = React.useState<string | null>(null);
  if (artifacts.length === 0) return null;
  const jobName = (id: number) => jobs.find((j) => j.id === id)?.name ?? "";

  const download = async (a: CiArtifact) => {
    setFailed(null);
    try {
      save(await downloadCiArtifact(run, a.name), `${a.name}.tar.gz`);
    } catch {
      setFailed(a.name);
    }
  };

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("ci.artifacts.title")}</CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-3 px-0 pb-3">
        {failed !== null && (
          <Alert variant="crit" className="mx-4">
            <AlertDescription>{t("ci.artifacts.failed", { name: failed })}</AlertDescription>
          </Alert>
        )}
        <ul className="flex flex-col">
          {artifacts.map((a) => (
            <li key={a.name} className="flex items-center gap-3 border-t border-hair px-4 py-2 first:border-t-0">
              <span className="min-w-0 flex-1">
                <span className="block truncate text-[13.5px] text-ink">{a.name}</span>
                <span className="block text-[12px] text-muted">
                  {t("ci.artifacts.from", { job: jobName(a.job), size: formatBytes(a.size) })}
                </span>
              </span>
              <Button variant="secondary" size="sm" onClick={() => void download(a)}>
                {t("ci.artifacts.download")}
              </Button>
            </li>
          ))}
        </ul>
      </CardContent>
    </Card>
  );
}
