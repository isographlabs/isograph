import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  brand,
  type PromiseWrapper,
  type ReadonlyCell,
} from '@isograph/runtime';
import type { Async, Result } from '../__isograph/types';
import { createCell } from './createCell';

export function loaded<R>(
  wrapper: PromiseWrapper<R>,
): ReadonlyCell<Async<Result<R>>> {
  const cell = createCell(asyncResult(wrapper));
  if (wrapper.result == null) {
    const update = () => cell.set(asyncResult(wrapper));
    wrapper.promise.then(update, update);
  }
  return cell;
}

function asyncResult<R>({ result }: PromiseWrapper<R>): Async<Result<R>> {
  if (result == null) {
    return brand<Async<Result<R>>>({ kind: 'Async.Pending', value: null });
  }
  return brand<Async<Result<R>>>({
    kind: 'Async.Ready',
    value: brand<Result<R>>(
      result.kind === 'Ok'
        ? { kind: 'Result.Ok', value: result.value }
        : { kind: 'Result.Err', value: null },
    ),
  });
}

export function latestRecord<R>(cell: ReadonlyCell<R>) {
  return {
    mergedSelectionSet<C>(
      construct: (record: R) => ItemCleanupPair<C>,
    ): ItemCleanupPair<ReadonlyCell<C>> {
      const [record, unsubscribe] = cell.subscribe((next) => {
        const disposePrevious = dispose;
        [value, dispose] = construct(next);
        constructed.set(value);
        disposePrevious();
      });
      let [value, dispose] = construct(record);
      const constructed = createCell(value);
      return [
        constructed,
        () => {
          unsubscribe();
          dispose();
        },
      ];
    },
    readerSelectionSet<C, T>(
      constructed: ReadonlyCell<C>,
      read: (record: C) => T,
    ): ReadonlyCell<T> {
      const [record] = constructed.subscribe((next) => result.set(read(next)));
      const result = createCell(read(record));
      return result;
    },
  };
}
