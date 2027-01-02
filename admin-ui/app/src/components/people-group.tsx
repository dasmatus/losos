import { Hint } from "@/components/hint";
import { PersonAvatar, type AvatarSize, type PersonLike } from "@/components/person";
import { AvatarGroup } from "@/components/ui/avatar-group";
import { cn } from "@/lib/utils";

/** Several people as one group of faces, whose tooltip names everyone, the
 *  ones behind the count too. Nobody draws nothing. */
export function PeopleGroup({
  people,
  say,
  size = "xs",
  max,
  className,
}: {
  people: readonly PersonLike[];
  /** The tooltip around the names: "Given to Eva, Jan". */
  say: (names: string) => string;
  size?: AvatarSize;
  max?: number;
  className?: string;
}) {
  if (people.length === 0) return null;
  const names = people.map((person) => person.displayName || person.name).join(", ");
  return (
    <Hint text={say(names)}>
      <span className={cn("inline-flex shrink-0 rounded-full", className)} data-people-group>
        <AvatarGroup size={size} max={max}>
          {people.map((person) => (
            <PersonAvatar key={person.name} person={person} size={size} data-person={person.name} />
          ))}
        </AvatarGroup>
      </span>
    </Hint>
  );
}
