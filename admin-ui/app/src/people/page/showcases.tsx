import { Button } from "@/components/ui/button";
import { Empty, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { useLoaded } from "@/home/load";
import type { Profile } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { myRepos } from "@/graph/repos/repos";
import type { Repo } from "@/repos/api";
import { gp } from "@/repos/paths";
import { BookOpen, MessagesSquare, Plus, Trophy } from "@keyline-icons/react";
import { writtenBy } from "../activity";
import { mapLoaded } from "../happenings";
import { Accolades } from "./accolades";
import { allShowcases, moved, theirRepos, type ProfilePage, type Showcase } from "./api";
import { Made } from "./made";
import type { Arranging } from "./showcase";
import { Words } from "./words";

/** Whether anyone but its owner has a reason to see a part they wrote. */
const written = (page: ProfilePage, part: Showcase): boolean =>
  part === "accolades" ? page.accolades.length > 0 : part === "words" ? page.words.body !== "" : true;

function Hidden({ page, busy, change }: { page: ProfilePage; busy: boolean; change: (next: Partial<ProfilePage>) => Promise<boolean> }) {
  const t = useT();
  const hidden = allShowcases.filter((part) => !page.showcases.includes(part));
  if (hidden.length === 0) return null;
  return (
    <div role="group" aria-label={t("profile.page.hidden")} className="flex flex-wrap items-center gap-2">
      {hidden.map((part) => (
        <Button key={part} size="sm" variant="secondary" disabled={busy} onClick={() => void change({ showcases: [...page.showcases, part] })} data-testid={`showcase-add-${part}`}>
          <KeylineIcon icon={Plus} size={15} aria-hidden="true" />
          {t(`profile.page.${part}`)}
        </Button>
      ))}
    </div>
  );
}

/** The parts of someone's page in the order they gave them. While its
 *  owner arranges it, every part shows, with its controls. */
export function Showcases({
  profile,
  page,
  arranging,
  busy,
  change,
}: {
  profile: Profile;
  page: ProfilePage;
  arranging: boolean;
  busy: boolean;
  change: (next: Partial<ProfilePage>) => Promise<boolean>;
}) {
  const t = useT();
  const on = (part: Showcase): boolean => page.showcases.includes(part);
  const forum = useLoaded(on("forum"), (signal) => writtenBy(profile, { signal }), profile.name);
  const repos = useLoaded(on("repos"), async (signal) => theirRepos(await myRepos<Repo[]>({ signal }), profile), profile.name);

  const controls = (part: Showcase, at: number): Arranging | undefined => {
    if (!arranging) return undefined;
    const step = (by: 1 | -1) => () => void change({ showcases: moved(page.showcases, at, by) });
    return {
      up: at === 0 ? undefined : step(-1),
      down: at === page.showcases.length - 1 ? undefined : step(1),
      hide: () => void change({ showcases: page.showcases.filter((other) => other !== part) }),
      busy,
    };
  };

  const draw = (part: Showcase, at: number) => {
    const mine = controls(part, at);
    if (part === "accolades") return <Accolades key={part} accolades={page.accolades} arranging={mine} save={(accolades) => change({ accolades })} />;
    if (part === "words") return <Words key={part} words={page.words} arranging={mine} save={(words) => change({ words })} />;
    if (part === "forum") {
      const lines = mapLoaded(forum, (items) =>
        items.map((item) => ({ key: item.url, href: item.url, title: item.title, detail: item.excerpt, at: item.at * 1000 })),
      );
      return <Made key={part} id={part} icon={MessagesSquare} title={t("shell.nav.forum")} lines={lines} arranging={mine} />;
    }
    const lines = mapLoaded(repos, (all) =>
      all.map((repo) => ({ key: repo.full_name, href: gp(`/${repo.full_name}`), title: repo.name, detail: repo.description, at: Date.parse(repo.updated) })),
    );
    return <Made key={part} id={part} icon={BookOpen} title={t("profile.page.repos")} lines={lines} arranging={mine} />;
  };

  const parts = page.showcases.filter((part) => arranging || written(page, part));
  const drawn = (part: Showcase): boolean =>
    arranging || (part === "forum" ? forum.state === "ready" && forum.value.length > 0 : part !== "repos" || (repos.state === "ready" && repos.value.length > 0));
  return (
    <div className="flex min-w-0 flex-col gap-4" data-testid="showcases">
      {parts.map((part) => draw(part, page.showcases.indexOf(part)))}
      {arranging && <Hidden page={page} busy={busy} change={change} />}
      {!parts.some(drawn) && (
        <Empty>
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <KeylineIcon icon={Trophy} strokeWidth={1.5} aria-hidden="true" />
            </EmptyMedia>
            <EmptyTitle>{t("profile.page.empty")}</EmptyTitle>
          </EmptyHeader>
        </Empty>
      )}
    </div>
  );
}
