import { useCell } from '@isograph/react';
import { githubCommentConnection } from './githubCommentConnection';
import type { Destination, Presentation } from './githubDestinationTypes';
import type { GithubNameWithOwner, GithubNumber } from './githubRoute';
import type { GithubUrl, GithubNodeId } from './githubViewScalars';
import { GithubViews } from './githubViews';
import { readResult } from './githubRequestResult';
export function IssueDestination({
  destination,
  nameWithOwner,
  number,
  presentation,
}: {
  readonly destination: Extract<
    Destination,
    { readonly kind: 'GithubDestination.Issue' }
  >;
  readonly nameWithOwner: GithubNameWithOwner;
  readonly number: GithubNumber;
  readonly presentation: Presentation;
}) {
  const { data, error, loading } = readResult(useCell(destination.result[0]));
  const issue = data?.repository.Some?.issue.Some;
  return (
    <GithubViews
      {...presentation}
      loading={loading}
      error={
        data != null && issue == null
          ? 'GitHub could not find this issue.'
          : error
      }
      intentExplanation={
        issue == null ? undefined : presentation.intentExplanation
      }
      data={{
        kind: 'GithubViewData.Discussion',
        nameWithOwner,
        number,
        tab: 'issues',
        discussion:
          issue == null
            ? undefined
            : {
                title: issue.title,
                body: issue.body,
                comments: githubCommentConnection(issue.comments),
                loadComments: destination.loadComments,
                id: issue.id as GithubNodeId,
                state: issue.closed === true ? 'closed' : 'open',
                url: `https://github.com/${nameWithOwner}/issues/${issue.number}` as GithubUrl,
              },
      }}
    />
  );
}
