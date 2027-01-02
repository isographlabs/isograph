import type {
  GithubNameWithOwner,
  GithubLogin,
  GithubRepositoryName,
} from './githubRoute';
import {
  loaderSource,
  destinationSources,
  generatedRequests,
} from './githubRequestSources';
import { UnavailablePage } from './githubUnavailablePage';
import type { GithubPage } from './githubDestinationTypes';
import { RepositoryDestination } from './githubRepositoryDestination';
import { ProfileDestination } from './githubProfileDestination';
import { IssueDestination } from './githubIssueDestination';
import { PullRequestDestination } from './githubPullRequestDestination';
import { GithubRepositorySectionDestination } from './GithubRepositorySectionDestination';
export function GithubDestinationView({
  page,
  showExplanations,
}: {
  readonly page: GithubPage;
  readonly showExplanations: boolean;
}) {
  const { destination, trigger } = page;
  if (destination.kind === 'GithubDestination.Unavailable')
    return <UnavailablePage route={destination.route} />;
  const intentExplanation =
    trigger === 'open'
      ? undefined
      : {
          text: `The ${trigger === 'focus' ? 'focused link' : 'hovered link'} started this Isograph entrypoint. Opening the link kept that same entrypoint, and this view reads its cell with useCell.`,
          sources: [
            loaderSource,
            {
              href:
                destination.kind === 'GithubDestination.RepositorySection'
                  ? destination.sources.request
                  : generatedRequests[destination.kind],
              label: 'Download the generated GraphQL request',
              download: true,
            },
            {
              href:
                destination.kind === 'GithubDestination.RepositorySection'
                  ? destination.sources.view
                  : destinationSources[destination.kind],
              label: 'Download the view that reads the retained entrypoint',
              download: true,
            },
          ],
        };
  const presentation = {
    showExplanations,
    intentExplanation,
    requestFailed: destination.requestFailed,
  };
  switch (destination.kind) {
    case 'GithubDestination.RepositorySection':
      return (
        <GithubRepositorySectionDestination
          destination={destination}
          presentation={presentation}
        />
      );
    case 'GithubDestination.Repository':
      return (
        <RepositoryDestination
          destination={destination}
          nameWithOwner={nameWithOwner(destination.route)}
          presentation={presentation}
        />
      );
    case 'GithubDestination.Profile':
      return (
        <ProfileDestination
          destination={destination}
          login={destination.route.login}
          presentation={presentation}
        />
      );
    case 'GithubDestination.Issue':
      return (
        <IssueDestination
          destination={destination}
          nameWithOwner={nameWithOwner(destination.route)}
          number={destination.route.number}
          presentation={presentation}
        />
      );
    case 'GithubDestination.PullRequest':
      return (
        <PullRequestDestination
          destination={destination}
          nameWithOwner={nameWithOwner(destination.route)}
          number={destination.route.number}
          presentation={presentation}
        />
      );
  }
}

function nameWithOwner(route: {
  readonly owner: GithubLogin;
  readonly name: GithubRepositoryName;
}): GithubNameWithOwner {
  return `${route.owner}/${route.name}` as GithubNameWithOwner;
}
