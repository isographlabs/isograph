import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import { log } from '../log';

export const edges = iso(`
  field<T> Connection<T>.edges to Edge<T> @description(
    "The edges stay in the order of the list."
  )
`)(({ self }) => {
  log('constructing', `Connection(${self.edges.length} edges).edges`);
  type EdgeOfSelf = (typeof self.edges)[number];
  return {
    mergedSelectionSet: <C>(
      construct: (edge: EdgeOfSelf) => ItemCleanupPair<C>,
    ) => joinCleanups(...self.edges.map(construct)),
    readerSelectionSet: <C, R>(
      constructed: ReadonlyArray<C>,
      read: (edge: C) => R,
    ) => constructed.map((edge) => read(edge)),
  };
});

export const pageInfo = iso(`
  field<T> Connection<T>.pageInfo to PageInfo
`)(({ self }) => {
  log('constructing', `Connection(${self.edges.length} edges).pageInfo`);
  return applyDirectly(self.pageInfo);
});

export const node = iso(`
  field<T> Edge<T>.node to T
`)(({ self }) => {
  log('constructing', `Edge(${self.cursor}).node`);
  return applyDirectly(self.node);
});

export const hasNextPage = iso(`
  field PageInfo.hasNextPage to Boolean @description("False on the last page.")
`)(({ self }) => {
  log('constructing', 'PageInfo.hasNextPage');
  return applyDirectly(self.hasNextPage);
});

export const endCursor = iso(`
  field PageInfo.endCursor to Option<Cursor> @description(
    "The next page starts after this cursor. An empty page has none."
  )
`)(({ self }) => {
  log('constructing', 'PageInfo.endCursor');
  return applyDirectly(self.endCursor);
});
