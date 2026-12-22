import * as React from "react";

/** `/mail?message=<id>`: opens that message once, then takes it off the
 *  address so a reload shows the inbox again. */
export function useOpenLink(open: (id: string) => void): void {
  const latest = React.useRef(open);
  latest.current = open;
  React.useEffect(() => {
    const search = new URLSearchParams(window.location.search);
    const id = search.get("message");
    if (id === null || id === "") return;
    latest.current(id);
    search.delete("message");
    const rest = search.toString();
    window.history.replaceState(window.history.state, "", window.location.pathname + (rest === "" ? "" : `?${rest}`) + window.location.hash);
  }, []);
}
