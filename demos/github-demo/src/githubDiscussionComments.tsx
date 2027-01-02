import { useConnectionSpecPagination } from '@isograph/react';
import type { GithubCommentConnection } from './githubCommentConnection';
import { GithubDiscussionBody } from './githubDiscussionBody';
import { GithubPagination } from './GithubPagination';
import type { GithubNameWithOwner } from './githubRoute';
import type { GithubUrl } from './githubViewScalars';
import type { GithubViewData } from './githubViewData';

type Discussion = NonNullable<
  Extract<
    GithubViewData,
    { readonly kind: 'GithubViewData.Discussion' }
  >['discussion']
>;

export function GithubDiscussionComments({
  repository,
  githubUrl,
  firstPage,
  load,
}: {
  readonly repository: GithubNameWithOwner;
  readonly githubUrl: GithubUrl;
  readonly firstPage: GithubCommentConnection;
  readonly load: Discussion['loadComments'];
}) {
  const { results, latest } = useConnectionSpecPagination(load, firstPage);
  const loading = latest.kind === 'Async.Pending';
  const error =
    latest.kind === 'Async.Ready' && latest.value.kind === 'Result.Err'
      ? 'GitHub could not load more comments.'
      : undefined;
  let loadMore: (() => void) | undefined;
  if (latest.kind === 'Async.Ready') {
    if (latest.value.kind === 'Result.Err') {
      loadMore = latest.value.value.retry;
    } else {
      loadMore = latest.value.value.fetchMore?.bind(null, 20);
    }
  }
  if (results.length === 0 && loadMore == null && !loading) return null;
  return (
    <section className="discussion" aria-label="Comments">
      <h2>Comments</h2>
      {results.map((comment) => (
        <article className="discussion-item" key={comment.id}>
          <GithubDiscussionBody
            repository={repository}
            body={comment.body}
            githubUrl={githubUrl}
            id={comment.id}
          />
        </article>
      ))}
      <GithubPagination loadMore={loadMore} loading={loading} error={error} />
    </section>
  );
}
