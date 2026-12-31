export function forecast(town: string, days: number, metric: boolean): string {
  return `${town}, ${days} days, ${metric ? "°C" : "°F"}`;
}
