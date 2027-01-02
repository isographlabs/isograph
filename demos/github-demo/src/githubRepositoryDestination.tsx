import { useCell } from '@isograph/react';
import type {
  RepositoryPage,
  Selected,
  Presentation,
} from './githubDestinationTypes';
import type { GithubNameWithOwner } from './githubRoute';
import type { GithubUrl, GithubStarCount } from './githubViewScalars';
import { GithubViews } from './githubViews';
import { readDestination, readResult } from './githubRequestResult';
export function RepositoryDestination({
  destination,
  nameWithOwner,
  presentation,
}: {
  readonly destination: RepositoryPage;
  readonly nameWithOwner: GithubNameWithOwner;
  readonly presentation: Presentation;
}) {
  const { selected, absent, error, loading } = readDestination(
    useCell(destination.result[0]),
  );
  if (selected != null) {
    return (
      <RepositoryDescription
        repository={selected.repository}
        presentation={presentation}
      />
    );
  }
  return (
    <GithubViews
      showExplanations={presentation.showExplanations}
      requestFailed={presentation.requestFailed}
      loading={loading}
      error={absent ? 'GitHub could not find this repository.' : error}
      data={{ kind: 'GithubViewData.Repository', nameWithOwner }}
    />
  );
}

function RepositoryDescription({
  repository,
  presentation,
}: {
  readonly repository: Selected<RepositoryPage['result'][0]>['repository'];
  readonly presentation: Presentation;
}) {
  const { data, error, loading } = readResult(
    useCell(repository.repositoryDescription),
  );
  const nameWithOwner = repository.nameWithOwner as GithubNameWithOwner;
  const { isPrivate, stargazerCount } = repository;
  return (
    <GithubViews
      {...presentation}
      loading={loading}
      error={error}
      intentExplanation={
        data == null ? undefined : presentation.intentExplanation
      }
      data={{
        kind: 'GithubViewData.Repository',
        nameWithOwner,
        repository: {
          isPrivate,
          stargazerCount: stargazerCount as GithubStarCount,
          description: data?.description.value,
          url: `https://github.com/${nameWithOwner}` as GithubUrl,
        },
      }}
    />
  );
}
