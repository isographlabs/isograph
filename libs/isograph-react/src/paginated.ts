import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import {
  mapPromiseWrapper,
  type PromiseWrapper,
  type ReadonlyCell,
  transpose,
} from '@isograph/runtime';
import { createRequests, type Requests } from './requests';

export type Page<T, TPageInfo> = {
  readonly edges: ReadonlyArray<T>;
  readonly pageInfo: TPageInfo;
};

/** What a field returns to give its readers a list of pages. */
export const paginated = <R, TPageInfo, TArgs>(
  load: (args: TArgs) => ItemCleanupPair<PromiseWrapper<Page<R, TPageInfo>>>,
  firstArgs: NoInfer<TArgs>,
) => ({
  noSelectionSet: () => null,
  mergedSelectionSet: <C>(construct: (record: R) => ItemCleanupPair<C>) =>
    createRequests(
      (args: TArgs): ItemCleanupPair<PromiseWrapper<Page<C, TPageInfo>>> => {
        const [wrapper, cancel] = load(args);
        const [page, dispose] = transpose(
          mapPromiseWrapper(wrapper, ({ edges, pageInfo }) => {
            const [constructed, cleanup] = joinCleanups(
              ...edges.map(construct),
            );
            return [{ edges: constructed, pageInfo }, cleanup] as const;
          }),
        );
        const [, cleanup] = joinCleanups([null, cancel], [null, dispose]);
        return [page, cleanup];
      },
      firstArgs,
    ),
  readerSelectionSet: <C, T extends object>(
    constructed: ReadonlyCell<Requests<Page<C, TPageInfo>, TArgs>>,
    read: (record: C) => T,
  ): ReadonlyCell<Requests<Page<T, TPageInfo>, TArgs>> => {
    const pages = new WeakMap<Page<C, TPageInfo>, Page<T, TPageInfo>>();
    function readPage(page: Page<C, TPageInfo>): Page<T, TPageInfo> {
      const existing = pages.get(page);
      if (existing != null) return existing;
      const created = {
        edges: page.edges.map((record) => read(record)),
        pageInfo: page.pageInfo,
      };
      pages.set(page, created);
      return created;
    }

    let values: ReadonlyArray<Page<T, TPageInfo>> = [];
    return mapCell(constructed, (state) => {
      if (state.values.length > values.length) {
        values = state.values.map(readPage);
      }
      switch (state.kind) {
        case 'Loaded':
          return { ...state, values };
        case 'Pending':
        case 'Failed':
          return {
            ...state,
            values,
            latest: mapPromiseWrapper(state.latest, readPage),
          };
      }
    });
  },
});

/** `get` returns the same object until `source` changes. */
function mapCell<T, U>(
  source: ReadonlyCell<T>,
  f: (value: T) => U,
): ReadonlyCell<U> {
  let last: { readonly from: T; readonly to: U } | null = null;
  return {
    subscribe: source.subscribe,
    get() {
      const from = source.get();
      if (last == null || !Object.is(last.from, from)) {
        last = { from, to: f(from) };
      }
      return last.to;
    },
  };
}
