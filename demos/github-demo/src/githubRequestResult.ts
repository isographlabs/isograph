import type { Async, Option, Result } from './__isograph/types';
export function readResult<T>(result: Result<Async<T>>) {
  return result.kind === 'Result.Err'
    ? { error: 'The GitHub request failed.' }
    : result.value.kind === 'Async.Pending'
      ? { loading: true }
      : { data: result.value.value };
}

export function readDestination<T>(result: Result<Async<Option<T>>>) {
  const { data, ...status } = readResult(result);
  return {
    ...status,
    selected: data?.value ?? undefined,
    absent: data?.kind === 'Option.None',
  };
}
