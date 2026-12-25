import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import type { ReactNode } from 'react';
import type { Request } from '../data-layer/request';

export function ReadRequest<T>({
  request,
  children,
}: {
  readonly request: Request<T>;
  readonly children: (value: T) => ReactNode;
}) {
  return children(readPromise(useCell(request.latest)));
}
