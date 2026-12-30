import * as React from "react";
import { ArrowRight } from "@keyline-icons/react";
import { Link } from "react-router-dom";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import { folderHref } from "./entry-open";

/** The folders down to this one, each a link. */
export function Crumbs({ path }: { path: string }) {
  const t = useT();
  const parts = path === "" ? [] : path.split("/");
  return (
    <nav aria-label={t("cloud.crumbs")} className="flex min-w-0 flex-wrap items-center gap-1 text-[19px] leading-tight">
      <Link to="/cloud/files" className={cn("font-semibold tracking-tight", parts.length > 0 && "text-muted hover:text-ink")}>
        {t("cloud.nav.files")}
      </Link>
      {parts.map((part, i) => (
        <React.Fragment key={i}>
          <KeylineIcon icon={ArrowRight} size={14} strokeWidth={1.5} color="currentColor" className="text-faint" aria-hidden="true" />
          {i === parts.length - 1 ? (
            <span className="truncate font-semibold tracking-tight" aria-current="page">
              {part}
            </span>
          ) : (
            <Link to={folderHref(parts.slice(0, i + 1).join("/"))} className="truncate text-muted hover:text-ink">
              {part}
            </Link>
          )}
        </React.Fragment>
      ))}
    </nav>
  );
}
