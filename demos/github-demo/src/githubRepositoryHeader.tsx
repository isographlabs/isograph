import type { GithubNameWithOwner } from './githubRoute';
import type { GithubRepository } from './githubViewData';
import { GithubRepositoryNavigation } from './GithubRepositoryNavigation';
export function RepositoryHeader({
  nameWithOwner,
  repository,
}: {
  readonly nameWithOwner: GithubNameWithOwner;
  readonly repository?: GithubRepository | null;
}) {
  const ownerEnd = nameWithOwner.indexOf('/');
  const owner = nameWithOwner.slice(0, ownerEnd);
  const name = nameWithOwner.slice(ownerEnd + 1);
  return (
    <>
      <header className="page-header">
        <p className="breadcrumbs">{owner}</p>{' '}
        <div className="row-main">
          <h1 className="page-heading">{name}</h1>
          {repository?.isPrivate != null && (
            <span className="repo-visibility">
              {repository.isPrivate ? 'Private' : 'Public'}
            </span>
          )}
        </div>
        {repository?.description != null && repository.description !== '' && (
          <p className="page-description">{repository.description}</p>
        )}
        {(repository?.stargazerCount != null || repository?.url != null) && (
          <div className="row-meta">
            {repository.stargazerCount != null && (
              <span>
                {repository.stargazerCount.toLocaleString()}{' '}
                {repository.stargazerCount === 1 ? 'star' : 'stars'}
              </span>
            )}
            {repository.url != null && (
              <a className="github-source" href={repository.url}>
                Open on GitHub
              </a>
            )}
          </div>
        )}
      </header>
      <GithubRepositoryNavigation
        nameWithOwner={nameWithOwner}
        current="overview"
      />
    </>
  );
}
