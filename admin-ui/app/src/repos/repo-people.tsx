import { PeopleGroup } from "@/components/people-group";
import { useT } from "@/lib/i18n-react";
import type { Repo } from "./api";
import { ask } from "./questions";
import { useFaces } from "./store";
import { useReadAside } from "./use-read";

/** Who works on a repository: its owner and everyone it is shared with. The
 *  box tells only people who may push, and one person is no group. */
export function RepoPeople({ repo }: { repo: Repo }) {
  const t = useT();
  const faces = useFaces();
  const writer = repo.permissions.push;
  const shared = useReadAside(writer ? ask.reviewers(repo.owner.login, repo.name, true) : null).data ?? [];
  if (shared.length === 0) return null;
  const people = [
    faces(repo.owner.login),
    ...shared.map((person) => {
      const face = faces(person.login);
      return face.displayName === person.login && person.full_name ? { ...face, displayName: person.full_name } : face;
    }),
  ];
  return <PeopleGroup people={people} max={5} say={(names) => t("gitPeople.here", { names })} />;
}
