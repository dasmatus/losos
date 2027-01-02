import * as React from "react";
import { FoldsContext } from "@/components/ui/folds-context";
import { cn } from "@/lib/utils";
import { PaneFold, SectionBadge } from "./folds";
import { GroupTitle } from "./rows";

/* One section of a settings pane: a group title and the groups under it.
 * Under a PaneFolds (folds.tsx) a titled section is one fold of the page's
 * accordion; anywhere else it is a plain section with the vertical rhythm
 * between groups. */

export interface PaneSectionProps extends Omit<React.ComponentPropsWithoutRef<"section">, "title"> {
  /** The group title. Under a PaneFolds it is a fold's trigger. */
  title?: string;
  /** What the section is for: a tooltip on the title. */
  hint?: React.ReactNode;
  /** A count beside the title, such as "3 of 8". */
  badge?: React.ReactNode;
  /** Under a PaneFolds, start closed even as the first fold of the page. */
  closed?: boolean;
}

export function PaneSection({ className, title, hint, badge, closed, children, ...props }: PaneSectionProps) {
  const folds = React.useContext(FoldsContext);
  if (title !== undefined && folds !== null) {
    return (
      <PaneFold folds={folds} title={title} hint={hint} badge={badge} closed={closed} className={className} {...props}>
        {children}
      </PaneFold>
    );
  }
  return (
    <section className={cn(folds === null && "mb-6 last:mb-0", className)} {...props}>
      {title !== undefined && (
        <GroupTitle hint={hint}>
          {title}
          {badge !== undefined && <SectionBadge>{badge}</SectionBadge>}
        </GroupTitle>
      )}
      {children}
    </section>
  );
}
