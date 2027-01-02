import { projectGithubComments } from '../githubCommentConnection';
import type {
  GithubLogin,
  GithubNumber,
  GithubRepositoryName,
} from '../githubRoute';
import type { GithubGlobals } from '../loadGithubEntrypoint';
import {
  githubCursorOption,
  loadGithubPaginationPage,
  type GithubCursor,
} from '../loadGithubPaginationPage';
import { githubIssueComments } from './githubIssue';
import { githubPullRequestComments } from './githubPullRequest';

type GithubDiscussionRoute = {
  readonly owner: GithubLogin;
  readonly name: GithubRepositoryName;
  readonly number: GithubNumber;
};

export function loadMoreIssueComments(
  globals: GithubGlobals,
  route: GithubDiscussionRoute,
  first: number,
  cursor: GithubCursor | null,
) {
  return loadGithubPaginationPage(
    globals,
    githubIssueComments,
    projectGithubComments,
    route.owner,
    route.name,
    route.number,
    first,
    githubCursorOption(cursor),
  );
}

export function loadMorePullRequestComments(
  globals: GithubGlobals,
  route: GithubDiscussionRoute,
  first: number,
  cursor: GithubCursor | null,
) {
  return loadGithubPaginationPage(
    globals,
    githubPullRequestComments,
    projectGithubComments,
    route.owner,
    route.name,
    route.number,
    first,
    githubCursorOption(cursor),
  );
}
