import { SetupPrompt } from "@/components/AppGrid";
import { SETUP_ROUTE } from "@/lib/apps";
import type { BoxHealth } from "@/lib/box-status";
import type { BlockMap } from "@/pages/page";
import { Greeting } from "./greeting";
import { MyBoards } from "./my-boards";
import { MyRepos } from "./my-repos";
import { QuickMessage } from "./quick-message";
import { RecentFiles } from "./recent-files";

/** What the desk's blocks read from the Overview. */
export interface DeskFacts {
  hostName: string;
  health: BoxHealth;
  showThemeSwitch: boolean;
  offerSetup: boolean;
}

type DeskBlock = "Greeting" | "Setup" | "RecentFiles" | "QuickMessage" | "Repos" | "Boards";

/* The Overview's own blocks for the person: the greeting, the setup
 * prompt, and the desk's four cards, one grid column each on a wide
 * screen. `use` reads the Overview's facts from its context. */
export function deskBlocks(use: () => DeskFacts): Pick<BlockMap<"overview">, DeskBlock> {
  return {
    Greeting() {
      const o = use();
      return <Greeting hostName={o.hostName} health={o.health} showThemeSwitch={o.showThemeSwitch} />;
    },
    Setup() {
      if (!use().offerSetup) return null;
      return (
        <div className="lg:col-span-2">
          <SetupPrompt setupRoute={SETUP_ROUTE} />
        </div>
      );
    },
    RecentFiles: ({ props }) => <RecentFiles count={deskCount(props["count"])} />,
    QuickMessage: () => <QuickMessage />,
    Repos: ({ props }) => <MyRepos count={deskCount(props["count"])} />,
    Boards: ({ props }) => <MyBoards count={deskCount(props["count"])} />,
  };
}

/** A card's `count` prop: how many rows, six unless the page says. */
function deskCount(count: unknown): number {
  const n = typeof count === "string" ? Number.parseInt(count, 10) : count;
  return typeof n === "number" && Number.isFinite(n) ? Math.min(20, Math.max(1, Math.round(n))) : 6;
}
