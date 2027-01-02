import type { GithubRepositoryListItem } from './data/githubRepositoryListPage';
import { GithubListFilter } from './GithubListFilter';
import { GithubLink, useGithubNavigationContext } from './githubNavigation';
import { githubFullNameHref } from './githubRoute';
import './githubRepositoryList.css';

export function GithubRepositoryList({
  repositories,
}: {
  readonly repositories: ReadonlyArray<GithubRepositoryListItem>;
}) {
  const { filter } = useGithubNavigationContext();
  const query = filter.trim().toLowerCase();
  const matches = repositories.filter(({ nameWithOwner }) =>
    nameWithOwner.toLowerCase().includes(query),
  );
  return (
    <>
      <GithubListFilter label="Filter by owner or repository name" />
      {matches.length === 0 ? (
        <p className="empty-state">
          {query === ''
            ? 'No repositories to display.'
            : 'No matching repositories.'}
        </p>
      ) : (
        <ul className="github-repository-list">
          {matches.map((repository) => (
            <GithubRepositoryRow key={repository.id} repository={repository} />
          ))}
        </ul>
      )}
    </>
  );
}

function GithubRepositoryRow({
  repository,
}: {
  readonly repository: GithubRepositoryListItem;
}) {
  const href = githubFullNameHref(repository.nameWithOwner);
  return (
    <li>
      <GithubLink className="row-link" href={href} rowId={href}>
        <span className="row-main">
          <span className="row-title">{repository.nameWithOwner}</span>
          {repository.isPrivate && (
            <span className="repo-visibility">Private</span>
          )}
        </span>
        {repository.description != null && (
          <p className="github-repository-description">
            {repository.description}
          </p>
        )}
        <span className="row-meta">
          {repository.starCount.toLocaleString()}{' '}
          {repository.starCount === 1 ? 'star' : 'stars'}
        </span>
      </GithubLink>
    </li>
  );
}
