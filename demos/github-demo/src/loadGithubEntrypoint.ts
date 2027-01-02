import type { ItemCleanupPair } from '@isograph/disposable-types';
import { createCell, type ReadonlyCell } from '@isograph/runtime';
import type { GraphQLFetch } from './__isograph/plugins/graphql/fetch';
import type { GraphQLStore } from './__isograph/plugins/graphql/store';

export type GithubGlobals = {
  readonly graphqlFetch: GraphQLFetch;
  readonly graphqlStore: GraphQLStore;
};

export function loadGithubEntrypoint<T, Args extends ReadonlyArray<unknown>>(
  globals: GithubGlobals,
  start: (globals: GithubGlobals, ...args: Args) => ItemCleanupPair<T>,
  ...args: Args
): {
  readonly result: ItemCleanupPair<T>;
  readonly requestFailed: ReadonlyCell<boolean>;
} {
  const requestFailed = createCell(false);
  let released = false;
  const graphqlFetch: GraphQLFetch = async (query, variables) => {
    try {
      const body = await globals.graphqlFetch(query, variables);
      if (
        body == null ||
        typeof body !== 'object' ||
        !('data' in body) ||
        body.data == null ||
        ('errors' in body && body.errors != null)
      ) {
        throw new Error('The GitHub request failed.');
      }
      return body;
    } catch (error) {
      if (!released) requestFailed.set(true);
      throw error;
    }
  };
  const [value, release] = start(
    { graphqlFetch, graphqlStore: globals.graphqlStore },
    ...args,
  );
  return {
    requestFailed,
    result: [
      value,
      () => {
        released = true;
        release();
      },
    ],
  };
}
