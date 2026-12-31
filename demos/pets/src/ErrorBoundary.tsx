import { Component, type ReactNode } from 'react';

export class ErrorBoundary extends Component<
  { readonly children: ReactNode },
  { readonly hasFailed: boolean }
> {
  override state = { hasFailed: false };

  static getDerivedStateFromError() {
    return { hasFailed: true };
  }

  override render() {
    return this.state.hasFailed ? (
      <p>The request failed. Does the server run at port 4100?</p>
    ) : (
      this.props.children
    );
  }
}
