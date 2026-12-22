import * as React from "react";
import { useInRouterContext } from "react-router-dom";
import { ArrowUpRight, BookOpen, Phone, Reply, Video } from "@keyline-icons/react";

import { buttonVariants } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { type IconComponent, KeylineIcon } from "@/lib/icon";
import type { NotificationAction, NotificationActionKind } from "@/lib/notification-actions";
import { useSiteLink } from "@/lib/site";
import { cn } from "@/lib/utils";

/* A notification's actions: icons only, each named for a screen reader and
 * by its tooltip. The same row is drawn on a toast and under the bell. */

const icons: Record<NotificationActionKind, IconComponent> = {
  open: ArrowUpRight,
  reply: Reply,
  call: Phone,
  video: Video,
  help: BookOpen,
};

interface ActionLinkProps {
  action: NotificationAction;
  className?: string;
  onFollow?: () => void;
}

/** One action as a link element, for a row here or a menu item's `render`. */
export function useActionLink(): (props: ActionLinkProps) => React.ReactElement {
  const t = useT();
  const link = useSiteLink();
  const routed = useInRouterContext();
  return ({ action, className, onFollow }) => {
    const label = t(`notifications.action.${action.kind}`);
    const props = {
      "aria-label": label,
      title: label,
      "data-notification-action": action.kind,
      className: cn(buttonVariants({ variant: "secondary", size: "icon-sm" }), "rounded-full", className),
      onClick: onFollow,
      children: <KeylineIcon icon={icons[action.kind]} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />,
    };
    if (action.newTab === true) return <a href={action.href} target="_blank" rel="noopener" {...props} />;
    // LosOS Chat reads its room from the hash, which only the browser's own
    // navigation tells it about.
    return routed && !action.href.startsWith("/chat/") ? link(action.href, props) : <a href={action.href} {...props} />;
  };
}

export function NotificationActions({
  actions,
  className,
  onFollow,
}: {
  actions: readonly NotificationAction[];
  className?: string;
  onFollow?: (action: NotificationAction) => void;
}) {
  const link = useActionLink();
  if (actions.length === 0) return null;
  return (
    <div className={cn("flex gap-1.5", className)}>
      {actions.map((action) => (
        <React.Fragment key={`${action.kind} ${action.href}`}>{link({ action, onFollow: () => onFollow?.(action) })}</React.Fragment>
      ))}
    </div>
  );
}
