/* Settings › Statistics: what Traefik counted for the apps' LAN ports, drawn
 * by the view the edge's manage page shares (src/statistics). No draft and
 * no Apply bar: the pane only reads. */

import { boxStatistics } from "@/statistics/box";
import { StatisticsView } from "@/statistics/view";
import { usePageRead } from "./box-read";

export function StatisticsPane() {
  const { state } = usePageRead(boxStatistics);
  return <StatisticsView state={state} />;
}
