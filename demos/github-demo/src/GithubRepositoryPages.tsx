import { useConnectionSpecPagination } from '@isograph/react';
import {
  githubRepositoryPageSize,
  type GithubRepositoryListPage,
  type LoadGithubRepositoryPage,
} from './data/githubRepositoryListPage';
import { GithubPagination } from './GithubPagination';
import { GithubRepositoryList } from './GithubRepositoryList';

export function GithubRepositoryPages({
  firstPage,
  loadRepositories,
}: {
  readonly firstPage: GithubRepositoryListPage;
  readonly loadRepositories: LoadGithubRepositoryPage;
}) {
  const { results, latest } = useConnectionSpecPagination(
    loadRepositories,
    firstPage,
  );
  const loading = latest.kind === 'Async.Pending';
  const failure =
    latest.kind === 'Async.Ready' && latest.value.kind === 'Result.Err'
      ? latest.value.value
      : null;
  const fetchMore =
    latest.kind === 'Async.Ready' && latest.value.kind === 'Result.Ok'
      ? latest.value.value.fetchMore
      : null;
  return (
    <>
      <GithubRepositoryList repositories={results} />
      <GithubPagination
        loading={loading}
        error={
          failure == null
            ? undefined
            : 'GitHub could not load more repositories.'
        }
        loadMore={
          failure?.retry ?? fetchMore?.bind(null, githubRepositoryPageSize)
        }
      />
    </>
  );
}
