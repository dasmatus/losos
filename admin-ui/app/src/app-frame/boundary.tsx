/* Shows an app's error in place of the app. */

import * as React from "react";
import { report } from "./runtime";

export class Boundary extends React.Component<{ children: React.ReactNode }, { error: string | null }> {
  #state = { error: null as string | null };
  get state() { return this.#state; }
  set state(value: { error: string | null }) { this.#state = value; }
  static getDerivedStateFromError(error: unknown) {
    return { error: error instanceof Error ? error.message : String(error) };
  }
  override componentDidCatch(error: unknown) {
    report(error instanceof Error ? error.message : String(error));
  }
  override render() {
    if (this.#state.error !== null) {
      return (
        <div className="lx-crash" role="alert">
          <strong>The app stopped.</strong>
          <code>{this.#state.error}</code>
        </div>
      );
    }
    return this.props.children;
  }
}
