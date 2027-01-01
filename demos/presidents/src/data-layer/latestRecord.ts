import {
  brand,
  createCell,
  type PromiseWrapper,
  type ReadonlyCell,
} from '@isograph/runtime';
import type { Async, Result } from '../__isograph/types';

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
