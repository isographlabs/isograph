import { Component, type ReactNode } from 'react';

type Props = {
  /** `reset` renders the children again. */
  readonly fallback: (reset: () => void) => ReactNode;
  readonly children: ReactNode;
};

export class ErrorBoundary extends Component<
  Props,
  { readonly hasFailed: boolean }
> {
  override state = { hasFailed: false };

  static getDerivedStateFromError() {
    return { hasFailed: true };
  }

  readonly #reset = () => this.setState({ hasFailed: false });

  override render() {
    return this.state.hasFailed
      ? this.props.fallback(this.#reset)
      : this.props.children;
  }
}
