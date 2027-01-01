import { useCell } from '@isograph/react';
import type { ReadonlyCell } from '@isograph/runtime';
import type { ReactNode } from 'react';

export function ReadCell<T>({
  cell,
  children,
}: {
  readonly cell: ReadonlyCell<T>;
  readonly children: (value: T) => ReactNode;
}) {
  return children(useCell(cell));
}
