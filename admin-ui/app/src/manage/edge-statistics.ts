import { statisticsRead } from "@/statistics/use-statistics";
import { statistics } from "@/graph/manage/boxes";

/** What the edge's own Traefik counted. */
export const edgeStatistics = statisticsRead("edge statistics", () => statistics());
