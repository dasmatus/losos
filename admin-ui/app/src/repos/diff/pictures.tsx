import * as React from "react";
import { useT } from "@/lib/i18n-react";
import type { MessageKey } from "@/lib/i18n";
import { cn } from "@/lib/utils";
import { oldName, type FileDiff } from "./file";

/** The two commits a diff is between, for the bytes of its pictures. */
export interface Ends {
  owner: string;
  repo: string;
  base: string | null;
  head: string | null;
}

/** Where the box serves a picture of a commit (backend/src/forge/pictures.rs). */
export function pictureAddress({ owner, repo }: Ends, commit: string, path: string): string {
  return `/repos/api/v1/repos/${[owner, repo, "raw", commit, ...path.split("/")].map(encodeURIComponent).join("/")}`;
}

/* A changed picture: the one before beside the one after, or the only one
 * there is. Each frame has a fixed height, so nothing on the page moves when
 * a picture arrives. */
export function Pictures({ file, ends }: { file: FileDiff; ends: Ends }) {
  const before = ends.base !== null && file.status !== "added" ? pictureAddress(ends, ends.base, oldName(file)) : null;
  const after = ends.head !== null && file.status !== "deleted" ? pictureAddress(ends, ends.head, file.filename) : null;
  const both = before !== null && after !== null;
  return (
    <div className={cn("grid gap-3 p-3", both && "sm:grid-cols-2")} data-pictures>
      {before !== null && <Picture src={before} label="gitFiles.before" name={oldName(file)} caption={both} />}
      {after !== null && <Picture src={after} label="gitFiles.after" name={file.filename} caption={both} />}
    </div>
  );
}

function Picture({ src, label, name, caption }: { src: string; label: MessageKey; name: string; caption: boolean }) {
  const t = useT();
  const [failed, setFailed] = React.useState(false);
  return (
    <figure className="flex min-w-0 flex-col gap-1.5">
      {caption && <figcaption className="text-[12.5px] font-medium text-ink">{t(label)}</figcaption>}
      <div className="flex h-80 items-center justify-center overflow-hidden rounded-control border border-line bg-sunk p-2">
        {failed ? (
          <p className="text-[13px] text-ink">{t("gitFiles.pictureFailed")}</p>
        ) : (
          <a href={src} target="_blank" rel="noreferrer" className="flex size-full items-center justify-center">
            <img src={src} alt={`${t(label)}: ${name}`} loading="lazy" className="max-h-full max-w-full object-contain" onError={() => setFailed(true)} />
          </a>
        )}
      </div>
    </figure>
  );
}
