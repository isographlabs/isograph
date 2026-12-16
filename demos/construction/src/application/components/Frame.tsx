import type { ReactNode } from 'react';

// Plain React components, with no data of their own.

/** A picture frame around `children`. */
export function Frame({ children }: { readonly children: ReactNode }) {
  return <span className="frame">{children}</span>;
}

/** A frame whose picture has not arrived. `children` says what it waits for. */
export function PendingFrame({ children }: { readonly children: ReactNode }) {
  return (
    <span className="frame frame-pending">
      <span className="frame-note">{children}</span>
    </span>
  );
}

/** A frame with no picture. `children` says why. */
export function EmptyFrame({ children }: { readonly children: ReactNode }) {
  return (
    <span className="frame frame-empty">
      <span className="frame-note">{children}</span>
    </span>
  );
}
