import {
  brand,
  createCell,
  mapCell,
  type NextChange,
  type PromiseWrapper,
  type ReadonlyCell,
} from '@isograph/runtime';
import type { Async, Result } from '../__isograph/types';

export function loaded<R>(
  wrapper: PromiseWrapper<R>,
): ReadonlyCell<Async<Result<R>>> {
  const result = createCell(wrapper.result);
  if (wrapper.result == null) {
    const update = () => result.set(wrapper.result);
    wrapper.promise.then(update, update);
  }
  return mapCell(result, asyncResult);
}

function asyncResult<R>(
  result: PromiseWrapper<R>['result'],
  nextChange: NextChange,
): Async<Result<R>> {
  if (result == null) {
    return brand<Async<Result<R>>>({
      kind: 'Async.Pending',
      value: nextChange(),
    });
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
