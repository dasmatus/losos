/** Seconds as `m:ss`, or `h:mm:ss` from an hour on. */
export function formatElapsed(total: number): string {
  const secs = Math.max(0, Math.floor(total));
  const hours = Math.floor(secs / 3600);
  const minutes = Math.floor((secs % 3600) / 60);
  const pad = (value: number): string => String(value).padStart(2, "0");
  return hours > 0 ? `${hours}:${pad(minutes)}:${pad(secs % 60)}` : `${minutes}:${pad(secs % 60)}`;
}
