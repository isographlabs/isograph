import { loadGithubEntrypoint } from './loadGithubEntrypoint';
import type { ReadonlyCell } from '@isograph/runtime';
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { GraphQLFetch } from './__isograph/plugins/graphql/fetch';
import { createGraphQLStore } from './__isograph/plugins/graphql/store';
import { githubViewer } from './data/githubViewer';
import type { LoadGithubRepositoryPage } from './data/githubRepositoryListPage';
import { loadViewerRepositories } from './data/githubViewerRepositories';
import { createGithubLoader } from './data/loadGithubDestination';
import { githubHref } from './githubRoute';
import { createGithubPageLoader } from './loadGithubPage';

type GithubBrowserSession = {
  readonly viewer: ReturnType<typeof githubViewer>[0];
  readonly viewerRequestFailed: ReadonlyCell<boolean>;
  readonly pages: ReturnType<typeof createGithubPageLoader>;
  readonly loadRepositories: LoadGithubRepositoryPage;
};

export function openGithubBrowserSession(
  onUnauthorized: () => void,
): ItemCleanupPair<GithubBrowserSession> {
  const graphqlStore = createGraphQLStore();
  const requestLifetime = new AbortController();
  const graphqlFetch: GraphQLFetch = async (query, variables) => {
    const response = await fetch('/graphql', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ query, variables }),
      signal: requestLifetime.signal,
    });
    if (response.status === 401 && !requestLifetime.signal.aborted) {
      requestLifetime.abort();
      onUnauthorized();
    }
    if (!response.ok)
      throw new Error(`GitHub returned HTTP ${response.status}.`);
    return response.json();
  };
  const {
    result: [viewer, releaseViewer],
    requestFailed: viewerRequestFailed,
  } = loadGithubEntrypoint({ graphqlStore, graphqlFetch }, githubViewer);
  const pages = createGithubPageLoader(
    createGithubLoader(graphqlFetch, graphqlStore),
    githubHref(window.location.pathname),
  );
  return [
    {
      viewer,
      viewerRequestFailed,
      pages,
      loadRepositories: loadViewerRepositories.bind(null, {
        graphqlFetch,
        graphqlStore,
      }),
    },
    () => {
      requestLifetime.abort();
      pages.cleanup();
      releaseViewer();
    },
  ];
}
