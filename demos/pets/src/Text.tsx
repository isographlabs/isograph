import { type PromiseWrapper, readPromise } from '@isograph/runtime';

export function Text({ promise }: { promise: PromiseWrapper<string> }) {
  return readPromise(promise);
}
