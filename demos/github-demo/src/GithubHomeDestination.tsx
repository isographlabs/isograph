import { useState } from 'react';
import type { LoadGithubRepositoryPage } from './data/githubRepositoryListPage';
import { GithubBrowserHome } from './GithubBrowserHome';
import type { GithubLogin } from './githubRoute';

export function GithubHomeDestination({
  login,
  failed,
  visible,
  loadRepositories,
}: {
  readonly login: GithubLogin | null;
  readonly failed: boolean;
  readonly visible: boolean;
  readonly loadRepositories: LoadGithubRepositoryPage;
}) {
  const [visited, setVisited] = useState(visible);
  if (visible && !visited) setVisited(true);
  if (!visible && !visited) return null;
  return (
    <div hidden={!visible}>
      {failed ? (
        <p role="alert">GitHub could not load your account.</p>
      ) : login == null ? (
        <p role="status">Loading your GitHub account…</p>
      ) : (
        <GithubBrowserHome login={login} loadRepositories={loadRepositories} />
      )}
    </div>
  );
}
