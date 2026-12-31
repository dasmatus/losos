import * as React from "react";

/** How long the presentation has run, as minutes and seconds. */
export function useClock(): string {
  const [began] = React.useState(() => Date.now());
  const [now, setNow] = React.useState(began);
  React.useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(timer);
  }, []);
  const seconds = Math.floor((now - began) / 1000);
  return `${String(Math.floor(seconds / 60)).padStart(2, "0")}:${String(seconds % 60).padStart(2, "0")}`;
}
