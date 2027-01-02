import { setFlagsFromString } from 'node:v8';
import { runInNewContext } from 'node:vm';
import type { Leftover } from './harness';

/**
 * Collects garbage and counts the derived nodes that are still reachable while
 * the sources are.
 */
export async function countReachable(
  leftovers: ReadonlyArray<Leftover>,
): Promise<number> {
  // A `WeakRef` keeps its target until the current task ends.
  await new Promise((resolve) => {
    setTimeout(resolve, 0);
  });
  setFlagsFromString('--expose-gc');
  const collect: unknown = runInNewContext('gc');
  if (typeof collect !== 'function') {
    throw new Error('V8 does not expose its garbage collector');
  }
  collect();
  return leftovers.reduce((count, { sources, derived }) => {
    const reachable = derived.filter((node) => node.deref() !== undefined);
    return sources.length === 0 ? count : count + reachable.length;
  }, 0);
}
