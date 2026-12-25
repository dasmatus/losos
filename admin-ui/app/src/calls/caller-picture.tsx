import * as React from "react";
import { PersonAvatar, type AvatarSize } from "@/components/person";
import { getProfiles, type Profile } from "@/lib/api";

let people: Promise<Profile[]> | null = null;

function profiles(): Promise<Profile[]> {
  people ??= getProfiles()
    .then((answer) => answer.people)
    .catch(() => {
      people = null;
      return [];
    });
  return people;
}

/** The caller's picture and colour from their profile on this box. Only the
 *  box's own people start its calls, so the ID's name is enough. */
export function CallerPicture({
  id,
  name,
  size = "md",
  className,
}: {
  id: string;
  name: string;
  size?: AvatarSize;
  className?: string;
}) {
  const local = /^@([^:]+):/.exec(id)?.[1] ?? id;
  const [found, setFound] = React.useState<Profile | null>(null);
  React.useEffect(() => {
    let live = true;
    void profiles().then((all) => live && setFound(all.find((one) => one.name === local) ?? null));
    return () => {
      live = false;
    };
  }, [local]);
  return <PersonAvatar aria-hidden person={found ?? { name: local, displayName: name }} size={size} className={className} />;
}
