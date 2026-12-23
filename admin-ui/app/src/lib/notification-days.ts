export type NotificationBucket = "today" | "yesterday" | "earlier";

/** Local-day groups, so "Today" follows the owner's clock rather than UTC. */
export function bucketFor(at: number, now: number): NotificationBucket {
  const midnight = (value: number): number => {
    const date = new Date(value);
    date.setHours(0, 0, 0, 0);
    return date.getTime();
  };
  const today = midnight(now);
  if (at >= today) return "today";
  const yesterday = new Date(today);
  yesterday.setDate(yesterday.getDate() - 1);
  if (at >= yesterday.getTime()) return "yesterday";
  return "earlier";
}
