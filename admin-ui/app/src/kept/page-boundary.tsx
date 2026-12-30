import * as React from "react";
import { NoPage } from "./no-page";
import { forgetRefused, NoAnswer } from "./use-kept";

interface Props {
  /** The page's address: a new one gets a fresh try. */
  at: string;
  children: React.ReactNode;
}

interface State {
  error: unknown;
  at: string;
}

/* Around the page, so one that cannot be drawn says why in its own place
 * and leaves the sidebar working. A box that is only slow gets its page
 * drawn as soon as it answers. */
export class PageBoundary extends React.Component<Props, State> {
  override state: State = { error: null, at: this.props.at };
  #stop: (() => void) | undefined;

  static getDerivedStateFromError(error: unknown): Partial<State> {
    return { error };
  }

  static getDerivedStateFromProps({ at }: Props, state: State): State | null {
    return at === state.at ? null : { error: null, at };
  }

  override componentDidCatch(): void {
    forgetRefused();
  }

  override componentDidUpdate(): void {
    this.#stop?.();
    this.#stop = undefined;
    const { error } = this.state;
    if (!(error instanceof NoAnswer)) return;
    this.#stop = error.whenAnswered(() => this.setState({ error: null }));
  }

  override componentWillUnmount(): void {
    this.#stop?.();
  }

  override render(): React.ReactNode {
    const { error } = this.state;
    if (error === null) return this.props.children;
    return <NoPage slow={error instanceof NoAnswer} />;
  }
}
