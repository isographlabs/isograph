import { useCell } from '@isograph/react';
import type { ReadonlyCell } from '@isograph/runtime';
import { useLayoutEffect } from 'react';
import { useGithubNavigationContext } from './githubNavigation';
import { RepositoryHeader } from './githubRepositoryHeader';
import { GithubProfilePage } from './githubProfilePage';
import { GithubDiscussionPage } from './githubDiscussionPage';
import { Explanation } from './githubExplanation';
import type { GithubExplanation, GithubViewData } from './githubViewData';
export function GithubViews({
  data,
  error,
  requestFailed,
  loading = false,
  showExplanations,
  intentExplanation,
  profileExplanation,
}: {
  readonly data: GithubViewData;
  readonly requestFailed: ReadonlyCell<boolean>;
  readonly error?: string;
  readonly loading?: boolean;
  readonly showExplanations: boolean;
  readonly intentExplanation?: GithubExplanation;
  readonly profileExplanation?: GithubExplanation;
}) {
  const failed = useCell(requestFailed);
  const message =
    error ?? (loading && failed ? 'The GitHub request failed.' : undefined);
  const { restoreScroll } = useGithubNavigationContext();
  useLayoutEffect(() => {
    restoreScroll();
  });
  return (
    <>
      {showExplanations && intentExplanation != null && (
        <Explanation
          heading="Why was this ready?"
          explanation={intentExplanation}
        />
      )}
      {message != null && (
        <p className="empty-state" role="alert">
          {message}
        </p>
      )}
      {loading && message == null && (
        <p className="page-loading" role="status">
          Loading page…
        </p>
      )}
      <GithubPage
        data={data}
        profileExplanation={showExplanations ? profileExplanation : undefined}
      />
    </>
  );
}

function GithubPage({
  data,
  profileExplanation,
}: {
  readonly data: GithubViewData;
  readonly profileExplanation?: GithubExplanation;
}) {
  switch (data.kind) {
    case 'GithubViewData.Repository':
      return (
        <RepositoryHeader
          nameWithOwner={data.nameWithOwner}
          repository={data.repository}
        />
      );
    case 'GithubViewData.Discussion':
      return <GithubDiscussionPage data={data} />;
    case 'GithubViewData.Profile':
      return (
        <GithubProfilePage
          data={data}
          profileExplanation={profileExplanation}
        />
      );
  }
}
