import { Link } from "react-router-dom";
import { Button, buttonVariants } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Plus } from "@keyline-icons/react";
import { gp } from "../paths";
import { useTracker } from "./store";

/* The ways on from an issue list: New issue once there is a board to put
 * it on, New board on All issues and wherever there is no board yet. The
 * board's form hands over to the new issue (new-project.tsx). */

export function newBoardPath(): string {
  return gp("/issues/new-project?board");
}

export function NewBoardLink({ variant = "primary" }: { variant?: "primary" | "secondary" }) {
  const t = useT();
  return (
    <Link to={newBoardPath()} className={buttonVariants({ variant })} data-new-board-link>
      <KeylineIcon icon={Plus} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      {t("tracker.board.new")}
    </Link>
  );
}

export function NewButtons({ all, onCreate }: { all: boolean; onCreate: () => void }) {
  const t = useT();
  const { home } = useTracker();
  if (home !== null && home.projects.length === 0) return <NewBoardLink />;
  return (
    <div className="flex items-center gap-3">
      {all && <NewBoardLink variant="secondary" />}
      <Button onClick={onCreate} data-new-issue>
        <KeylineIcon icon={Plus} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("tracker.new")}
        <kbd className="rounded-sm bg-surface/20 px-1 text-[11px]">C</kbd>
      </Button>
    </div>
  );
}
