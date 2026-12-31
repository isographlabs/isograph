import type { ReactNode } from 'react';

export function Frame({ children }: { readonly children: ReactNode }) {
  return <span className="frame">{children}</span>;
}

export function PendingFrame({ children }: { readonly children: ReactNode }) {
  return (
    <span className="frame frame-pending">
      <span className="frame-note">{children}</span>
    </span>
  );
}

export function EmptyFrame({ children }: { readonly children: ReactNode }) {
  return (
    <span className="frame frame-empty">
      <span className="frame-note">{children}</span>
    </span>
  );
}
