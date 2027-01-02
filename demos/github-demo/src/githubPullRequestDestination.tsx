import { useCell } from '@isograph/react';
import { githubCommentConnection } from './githubCommentConnection';
import type { Destination, Presentation } from './githubDestinationTypes';
import type { GithubNameWithOwner, GithubNumber } from './githubRoute';
import type { GithubUrl, GithubNodeId } from './githubViewScalars';
import { GithubViews } from './githubViews';
import { readResult } from './githubRequestResult';
export function PullRequestDestination({
  destination,
  nameWithOwner,
  number,
  presentation,
}: {
  readonly destination: Extract<
    Destination,
    { readonly kind: 'GithubDestination.PullRequest' }
  >;
  readonly nameWithOwner: GithubNameWithOwner;
  readonly number: GithubNumber;
  readonly presentation: Presentation;
}) {
  const { data, error, loading } = readResult(useCell(destination.result[0]));
  const pullRequest = data?.repository.Some?.pullRequest.Some;
  return (
    <GithubViews
      {...presentation}
      loading={loading}
      error={
        data != null && pullRequest == null
          ? 'GitHub could not find this pull request.'
          : error
      }
      intentExplanation={
        pullRequest == null ? undefined : presentation.intentExplanation
      }
      data={{
        kind: 'GithubViewData.Discussion',
        nameWithOwner,
        number,
        tab: 'pulls',
        discussion:
          pullRequest == null
            ? undefined
            : {
                title: pullRequest.title,
                body: pullRequest.body,
                comments: githubCommentConnection(pullRequest.comments),
                loadComments: destination.loadComments,
                id: pullRequest.id as GithubNodeId,
                state:
                  pullRequest.merged === true
                    ? 'merged'
                    : pullRequest.closed === true
                      ? 'closed'
                      : pullRequest.isDraft === true
                        ? 'draft'
                        : 'open',
                url: `https://github.com/${nameWithOwner}/pull/${pullRequest.number}` as GithubUrl,
              },
      }}
    />
  );
}
