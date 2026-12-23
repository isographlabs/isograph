import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  transpose,
} from '@isograph/runtime';

/**
 * What a field returns to give its readers a function that loads one record.
 * The reader disposes each record that it loads.
 *
 * This is temporary. It is deleted when a field can select a `loadable`.
 */
export const paginated = <R, TArgs>(
  load: (args: TArgs) => ItemCleanupPair<PromiseWrapper<R>>,
) => ({
  noSelectionSet: () => load,
  mergedSelectionSet: <C>(
    construct: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<(args: TArgs) => ItemCleanupPair<PromiseWrapper<C>>> => [
    (args) => {
      const [wrapper, cancel] = load(args);
      const [constructed, dispose] = transpose(
        mapPromiseWrapper(wrapper, construct),
      );
      return [
        constructed,
        () => {
          dispose();
          cancel();
        },
      ];
    },
    () => {},
  ],
  readerSelectionSet:
    <C, T extends object>(
      loadConstructed: (args: TArgs) => ItemCleanupPair<PromiseWrapper<C>>,
      read: (record: C) => T,
    ) =>
    (args: TArgs): ItemCleanupPair<PromiseWrapper<T>> => {
      const [constructed, cleanup] = loadConstructed(args);
      return [mapPromiseWrapper(constructed, read), cleanup];
    },
});
