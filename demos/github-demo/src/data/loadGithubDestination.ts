import {
  loadGithubEntrypoint,
  type GithubGlobals,
} from '../loadGithubEntrypoint';
import { parseGithubRoute, type GithubLogin } from '../githubRoute';
import {
  githubCursorOption,
  loadGithubPaginationPage,
  type GithubCursor,
} from '../loadGithubPaginationPage';
import type { GraphQLFetch } from '../__isograph/plugins/graphql/fetch';
import type { GraphQLStore } from '../__isograph/plugins/graphql/store';
import { githubIssue } from './githubIssue';
import {
  githubProfile,
  githubProfileRepositories,
  projectProfileRepositories,
} from './githubProfile';
import { githubPullRequest } from './githubPullRequest';
import { githubRepository } from './githubRepository';
import {
  loadMoreIssueComments,
  loadMorePullRequestComments,
} from './loadGithubDiscussionComments';
import { loadGithubRepositorySection } from './loadGithubRepositorySection';

export function createGithubLoader(
  graphqlFetch: GraphQLFetch,
  graphqlStore: GraphQLStore,
) {
  return loadDestination.bind(null, { graphqlFetch, graphqlStore });
}

function loadDestination(
  globals: {
    readonly graphqlFetch: GraphQLFetch;
    readonly graphqlStore: GraphQLStore;
  },
  pathname: string,
) {
  const route = parseGithubRoute(pathname);
  switch (route?.kind) {
    case undefined:
    case 'GithubRoute.Home':
    case 'GithubRoute.Issues':
      return { kind: 'GithubDestination.Unavailable', route } as const;
    case 'GithubRoute.People':
    case 'GithubRoute.Pulls':
      return loadGithubRepositorySection(
        globals,
        route.owner,
        route.name,
        route.kind,
      );
    case 'GithubRoute.Profile':
      return {
        kind: 'GithubDestination.Profile',
        route,
        loadRepositories: loadRepositories.bind(null, globals, route.login),
        ...loadGithubEntrypoint(globals, githubProfile, route.login),
      } as const;
    case 'GithubRoute.Repository':
      return {
        kind: 'GithubDestination.Repository',
        route,
        ...loadGithubEntrypoint(
          globals,
          githubRepository,
          route.owner,
          route.name,
        ),
      } as const;
    case 'GithubRoute.Issue':
      return {
        kind: 'GithubDestination.Issue',
        route,
        loadComments: loadMoreIssueComments.bind(null, globals, route),
        ...loadGithubEntrypoint(
          globals,
          githubIssue,
          route.owner,
          route.name,
          route.number,
        ),
      } as const;
    case 'GithubRoute.PullRequest':
      return {
        kind: 'GithubDestination.PullRequest',
        route,
        loadComments: loadMorePullRequestComments.bind(null, globals, route),
        ...loadGithubEntrypoint(
          globals,
          githubPullRequest,
          route.owner,
          route.name,
          route.number,
        ),
      } as const;
  }
}

function loadRepositories(
  globals: GithubGlobals,
  login: GithubLogin,
  _first: number,
  after: GithubCursor | null,
) {
  return loadGithubPaginationPage(
    globals,
    githubProfileRepositories,
    projectProfileRepositories,
    login,
    githubCursorOption(after),
  );
}
