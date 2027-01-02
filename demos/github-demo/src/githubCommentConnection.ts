import type { Root__IssueComments__param } from './__isograph/entities/Root/fields/IssueComments/param_type';
import type { GithubCursor } from './loadGithubPaginationPage';
import type { GithubNodeId } from './githubViewScalars';

type CommentSelection = Extract<
  ReturnType<Root__IssueComments__param['data']['getUnsafe']>,
  { readonly kind: 'Result.Ok' }
>['value'];

type CommentPageSelection = Extract<
  CommentSelection,
  { readonly kind: 'Async.Ready' }
>['value'];

type Comments = NonNullable<
  NonNullable<CommentPageSelection['repository']['Some']>['discussion']['Some']
>['comments'];

export type GithubComment = {
  readonly id: GithubNodeId;
  readonly body: string;
};

export type GithubCommentConnection = {
  readonly edges: ReadonlyArray<GithubComment>;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly endCursor: GithubCursor | null;
  };
};

export function githubCommentConnection({
  nodes,
  pageInfo,
}: Comments): GithubCommentConnection {
  const edges: GithubComment[] = [];
  if (nodes.kind === 'Option.Some') {
    for (const { Some: comment } of nodes.value) {
      if (comment != null)
        edges.push({ id: comment.id as GithubNodeId, body: comment.body });
    }
  }
  const endCursor =
    pageInfo.endCursor.kind === 'Option.Some'
      ? (pageInfo.endCursor.value as GithubCursor)
      : null;
  return {
    edges,
    pageInfo: {
      hasNextPage: pageInfo.hasNextPage && endCursor != null,
      endCursor,
    },
  };
}

export function projectGithubComments(selection: CommentPageSelection) {
  const comments = selection.repository.Some?.discussion.Some?.comments;
  return comments == null ? null : githubCommentConnection(comments);
}
