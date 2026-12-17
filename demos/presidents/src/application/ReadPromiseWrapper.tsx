import { type PromiseWrapper, readPromise } from '@isograph/runtime';
import type { ReactNode } from 'react';

export function ReadPromiseWrapper<T>({
  wrapper,
  children,
}: {
  readonly wrapper: PromiseWrapper<T>;
  readonly children: (value: T) => ReactNode;
}) {
  return children(readPromise(wrapper));
}
