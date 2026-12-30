/* The box's own source for the Statistics widget and page: lososd's
 * GET /api/statistics. */

import { getStatistics } from "@/lib/api";
import { statisticsRead } from "./use-statistics";

export const boxStatistics = statisticsRead("statistics", () => getStatistics());
