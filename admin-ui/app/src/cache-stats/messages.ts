/* The catalogue of this page alone. scripts/build-cache-stats.ts puts it in
 * the place of src/i18n, whose text for every LosOS app is most of a
 * megabyte that this page never shows. */
import cacheStats from "@/i18n/cache-stats";
import statistics from "@/i18n/statistics";
import widgets from "@/i18n/widgets";

export type { Entry, Plural, Text } from "@/i18n/define";

const messages = { ...cacheStats, ...statistics, ...widgets };

export { messages as MESSAGES };
