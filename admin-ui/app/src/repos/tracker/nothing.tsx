import { Link } from "react-router-dom";
import { Button, buttonVariants } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { ListTodo, Plus } from "@keyline-icons/react";
import { gp } from "../paths";
import type { Scope } from "./screen";
import { useTracker } from "./store";

/* An issue list with nothing in it. On a box with no project yet, New
 * issue has nowhere to go, so the way on is New board: a project with no
 * repository behind it. */
export function Nothing({ scope, filtered, onCreate }: { scope: Scope; filtered: boolean; onCreate: () => void }) {
  const t = useT();
  const { home } = useTracker();
  const noProjects = home !== null && home.projects.length === 0;
  return (
    <Empty className="m-4 border-0" data-issues-empty={noProjects ? "no-projects" : undefined}>
      <EmptyHeader>
        <EmptyMedia variant="icon">
          <KeylineIcon icon={ListTodo} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </EmptyMedia>
        <EmptyTitle>
          {noProjects
            ? t("tracker.empty.noProjects")
            : filtered
              ? t("tracker.empty.filtered")
              : scope.kind === "mine"
                ? t("tracker.empty.mine")
                : t("tracker.empty.none")}
        </EmptyTitle>
        <EmptyDescription>{noProjects ? t("tracker.empty.noProjectsBody") : t("tracker.empty.body")}</EmptyDescription>
      </EmptyHeader>
      {noProjects ? (
        <Link to={gp("/issues/new-project?board")} className={buttonVariants({ variant: "primary" })}>
          <KeylineIcon icon={Plus} aria-hidden="true" />
          {t("tracker.board.new")}
        </Link>
      ) : (
        <Button variant="secondary" onClick={onCreate}>
          {t("tracker.new")}
        </Button>
      )}
    </Empty>
  );
}
