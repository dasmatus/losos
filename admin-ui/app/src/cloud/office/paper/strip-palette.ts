/* The strip's actions as the command palette's "LosOS Office" group, while
 * a document is open: every button, every insert, each paragraph style and
 * slide layout, page setup and zoom. */

import type { MessageKey } from "@/lib/i18n";
import { SLIDE_LAYOUTS } from "@/mdx/schema";
import { useAppActions, type AppAction } from "@/palette/app-actions";
import { setSlideLayout, setStyle } from "./commands";
import type { InsertItem } from "./strip-inserts";
import type { StripAction } from "./strip-actions";
import type { StripProps } from "./strip";
import { STYLES } from "./strip";
import { STEP } from "./sync";
import { File, LayoutDashboard, Maximize, Minus, Pilcrow, Plus } from "@keyline-icons/react";

interface Sources {
  groups: StripAction[][];
  inserts: InsertItem[];
  props: StripProps;
  t: (key: MessageKey, vars?: Record<string, string | number>) => string;
}

export function useStripPalette({ groups, inserts, props, t }: Sources): void {
  const { view, kind, zoom, onZoom } = props;
  const dispatch = (cmd: import("prosemirror-state").Command) => {
    if (view === null) return;
    cmd(view.state, (tr) => view.dispatch(tr.setMeta(STEP, true)), view);
    view.focus();
  };
  const ready = !props.disabled && view !== null;
  const actions: AppAction[] = [
    ...groups.flat().map((a) => ({
      id: a.id,
      title: a.label,
      icon: a.icon,
      ...(a.keys === undefined ? {} : { keys: [a.keys] }),
      hidden: !ready || a.hidden === true || a.enabled === false,
      run: a.run,
    })),
    ...STYLES.map(([level, key]) => ({
      id: `style-${level}`,
      title: t("paper.named.style", { name: t(key) }),
      icon: Pilcrow,
      hidden: !ready,
      run: () => dispatch(setStyle(level)),
    })),
    ...inserts.map((i) => ({
      id: `insert-${i.id}`,
      title: t("paper.named.insert", { name: t(i.label) }),
      icon: Plus,
      hidden: !ready,
      run: i.run,
    })),
    ...SLIDE_LAYOUTS.map((value) => ({
      id: `layout-${value}`,
      title: t("paper.named.layout", { name: t(`paper.layout.${value}` as MessageKey) }),
      icon: LayoutDashboard,
      hidden: !ready || kind !== "slides",
      run: () => dispatch(setSlideLayout(value)),
    })),
    { id: "pageSetup", title: t("paper.pageSetup"), icon: File, hidden: !ready || kind !== "paper", run: props.onPageSetup },
    { id: "zoomIn", title: t("office.zoomIn"), icon: Plus, words: "zoom", hidden: zoom >= 2, run: () => onZoom(Math.min(2, Math.round((zoom + 0.1) * 10) / 10)) },
    { id: "zoomOut", title: t("office.zoomOut"), icon: Minus, words: "zoom", hidden: zoom <= 0.5, run: () => onZoom(Math.max(0.5, Math.round((zoom - 0.1) * 10) / 10)) },
    { id: "zoomReset", title: t("paper.zoom.reset"), icon: Maximize, words: "zoom 100%", hidden: zoom === 1, run: () => onZoom(1) },
  ];
  useAppActions(t("paper.app"), actions);
}
