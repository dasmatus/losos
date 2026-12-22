import { PersonAvatar, type AvatarSize } from "@/components/person";
import { Badge } from "@/components/ui/badge";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { PersonPopover } from "@/people/person-popover";
import { useFaces } from "./store";

export function BotBadge() {
  const t = useT();
  return (
    <Badge variant="local" className="px-1.5 py-0 text-[11px]">
      {t("git.bot")}
    </Badge>
  );
}

/** A person's face and name; a bot carries its badge. Someone with a
 *  profile on this box opens their card, unless `plain` says the name sits
 *  inside a control of its own. */
export function Person({
  login,
  name,
  bot = false,
  size = "xs",
  plain = false,
  className,
}: {
  login: string;
  /** The name to show when the box has no profile for this account. */
  name?: string;
  bot?: boolean;
  size?: AvatarSize;
  plain?: boolean;
  className?: string;
}) {
  const faces = useFaces();
  const known = faces(login);
  const face = name !== undefined && known.displayName === login ? { ...known, displayName: name } : known;
  const drawn = (
    <>
      <PersonAvatar person={face} size={size} />
      <span className="truncate font-medium text-ink" title={login}>
        {face.displayName || login}
      </span>
    </>
  );
  // Only a profile carries a colour, so an account without one stays text.
  const profiled = known.accent !== undefined && !bot && !plain;
  return (
    <span className={cn("inline-flex min-w-0 items-center gap-2", className)}>
      {profiled ? (
        <PersonPopover who={{ name: known.name, displayName: face.displayName }} className="inline-flex items-center gap-2">
          {drawn}
        </PersonPopover>
      ) : (
        drawn
      )}
      {bot && <BotBadge />}
    </span>
  );
}
