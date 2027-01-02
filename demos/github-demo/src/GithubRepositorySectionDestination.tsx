import { useCell, useConnectionSpecPagination } from '@isograph/react';
import type { Presentation } from './githubDestinationTypes';
import { GithubListFilter } from './GithubListFilter';
import { GithubLink } from './GithubLink';
import { GithubPagination } from './GithubPagination';
import { GithubRepositoryNavigation } from './GithubRepositoryNavigation';
import { useGithubNavigationContext } from './GithubNavigationContext';
import { Explanation } from './githubExplanation';
import './githubRepositorySectionList.css';
import {
  githubSectionPageSize,
  type GithubSectionPage,
  type loadGithubRepositorySection,
} from './data/loadGithubRepositorySection';

type Destination = ReturnType<typeof loadGithubRepositorySection>;

export function GithubRepositorySectionDestination({
  destination,
  presentation,
}: {
  readonly destination: Destination;
  readonly presentation: Presentation;
}) {
  const first = useCell(destination.result[0]);
  const people = destination.route.kind === 'GithubRoute.People';
  return (
    <>
      <header className="page-header">
        <p className="breadcrumbs">{destination.nameWithOwner}</p>
        <h1 className="page-heading">{people ? 'People' : 'Pull requests'}</h1>
        {people && (
          <p className="page-description">
            People who can be assigned issues in this repository.
          </p>
        )}
        <GithubRepositoryNavigation
          nameWithOwner={destination.nameWithOwner}
          current={people ? 'people' : 'pulls'}
        />
      </header>
      {presentation.showExplanations &&
        presentation.intentExplanation != null &&
        first.kind === 'Async.Ready' &&
        first.value.kind === 'Result.Ok' && (
          <Explanation
            heading="Why was this ready?"
            explanation={presentation.intentExplanation}
          />
        )}
      <GithubListFilter
        label={people ? 'Filter people' : 'Filter pull requests'}
      />
      {first.kind === 'Async.Pending' ? (
        <p role="status">Loading…</p>
      ) : first.value.kind === 'Result.Err' ? (
        <p role="alert">GitHub could not load this list.</p>
      ) : (
        <SectionRows
          key={destination.nameWithOwner + destination.route.kind}
          destination={destination}
          first={first.value.value}
        />
      )}
    </>
  );
}

function SectionRows({
  destination,
  first,
}: {
  readonly destination: Destination;
  readonly first: GithubSectionPage;
}) {
  const nav = useGithubNavigationContext();
  const { results, latest } = useConnectionSpecPagination(
    destination.loadPage,
    first,
  );
  const query = nav.filter.trim().toLowerCase();
  const rows = results.filter((row) =>
    (row.title + ' ' + row.detail).toLowerCase().includes(query),
  );
  const next = latest.kind === 'Async.Ready' ? latest.value : null;
  const fetchMore = next?.kind === 'Result.Ok' ? next.value.fetchMore : null;
  const error =
    next?.kind === 'Result.Err'
      ? 'GitHub could not load the next page.'
      : undefined;
  const more =
    next?.kind === 'Result.Err'
      ? next.value.retry
      : fetchMore?.bind(null, githubSectionPageSize);
  return (
    <>
      {rows.length === 0 && (
        <p className="empty-state">
          {query !== '' ? 'No matches in the loaded pages.' : 'No results.'}
        </p>
      )}
      <ul className="row-list">
        {rows.map((row) => (
          <li key={row.id} className="list-row">
            <GithubLink href={row.href} rowId={row.href} className="row-link">
              <span className="row-title">{row.title}</span>
              {row.detail !== '' && (
                <span className="row-meta">{row.detail}</span>
              )}
            </GithubLink>
          </li>
        ))}
      </ul>
      <GithubPagination
        key={destination.nameWithOwner}
        loading={latest.kind === 'Async.Pending'}
        loadMore={more}
        error={error}
      />
    </>
  );
}
