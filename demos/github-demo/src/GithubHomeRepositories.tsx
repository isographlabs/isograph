import { ParentCache } from '@isograph/disposable-types';
import { useCell } from '@isograph/react';
import { useLazyDisposableState } from '@isograph/react-disposable-state';
import { useState } from 'react';
import {
  githubRepositoryPageSize,
  type LoadGithubRepositoryPage,
} from './data/githubRepositoryListPage';
import { GithubPagination } from './GithubPagination';
import { GithubRepositoryPages } from './GithubRepositoryPages';

export function GithubHomeRepositories({
  load,
}: {
  readonly load: LoadGithubRepositoryPage;
}) {
  const [attempt, setAttempt] = useState(0);
  return (
    <FirstPage
      key={attempt}
      load={load}
      retry={() => setAttempt(attempt + 1)}
    />
  );
}

function FirstPage({
  load,
  retry,
}: {
  readonly load: LoadGithubRepositoryPage;
  readonly retry: () => void;
}) {
  const [cache] = useState(
    () => new ParentCache(() => load(githubRepositoryPageSize, null)),
  );
  const { state } = useLazyDisposableState(cache);
  const first = useCell(state);
  if (first.kind === 'Async.Pending')
    return (
      <p role="status" className="page-loading">
        Loading repositories…
      </p>
    );
  if (first.value.kind === 'Result.Err')
    return (
      <GithubPagination
        loading={false}
        error="GitHub could not load your repositories."
        loadMore={retry}
      />
    );
  return (
    <GithubRepositoryPages
      firstPage={first.value.value}
      loadRepositories={load}
    />
  );
}
