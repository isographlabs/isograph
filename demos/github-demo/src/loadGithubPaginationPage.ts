import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { AsyncResult } from '@isograph/react';
import { createCell, type Cell, type ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result } from './__isograph/types';
import {
  loadGithubEntrypoint,
  type GithubGlobals,
} from './loadGithubEntrypoint';

declare const cursorBrand: unique symbol;
export type GithubCursor = string & { readonly [cursorBrand]: true };

export function githubCursorOption(after: GithubCursor | null): Option<string> {
  return after == null
    ? ({ kind: 'Option.None', value: null } as Option<string>)
    : ({ kind: 'Option.Some', value: after as string } as Option<string>);
}

export function loadGithubPaginationPage<
  S,
  T,
  Args extends ReadonlyArray<unknown>,
>(
  globals: GithubGlobals,
  start: (
    globals: GithubGlobals,
    ...args: Args
  ) => ItemCleanupPair<ReadonlyCell<Result<Async<S>>>>,
  project: (selection: S) => T | null,
  ...args: Args
): ItemCleanupPair<ReadonlyCell<AsyncResult<T>>> {
  const {
    result: [selection, release],
    requestFailed,
  } = loadGithubEntrypoint(globals, start, ...args);
  const page = createCell(
    projectPage(requestFailed.getUnsafe(), project, selection.getUnsafe()),
  );
  const sources = { selection, requestFailed, project };
  const update = (updatePage<S, T>).bind(null, page, sources);
  const [, unsubscribeSelection] = selection.subscribe(update);
  const [, unsubscribeFailure] = requestFailed.subscribe(update);
  return [
    page,
    () => {
      unsubscribeSelection();
      unsubscribeFailure();
      release();
    },
  ];
}

function updatePage<S, T>(
  page: Cell<AsyncResult<T>>,
  sources: {
    readonly selection: ReadonlyCell<Result<Async<S>>>;
    readonly requestFailed: ReadonlyCell<boolean>;
    readonly project: (selection: S) => T | null;
  },
) {
  page.set(
    projectPage(
      sources.requestFailed.getUnsafe(),
      sources.project,
      sources.selection.getUnsafe(),
    ),
  );
}

function projectPage<S, T>(
  failed: boolean,
  project: (selection: S) => T | null,
  result: Result<Async<S>>,
): AsyncResult<T> {
  if (result.kind === 'Result.Ok') {
    if (result.value.kind === 'Async.Ready') {
      const page = project(result.value.value);
      if (page != null)
        return {
          kind: 'Async.Ready',
          value: { kind: 'Result.Ok', value: page },
        };
    } else if (!failed) {
      return result.value;
    }
  }
  return {
    kind: 'Async.Ready',
    value: { kind: 'Result.Err', value: 'GitHub could not load this page.' },
  };
}
