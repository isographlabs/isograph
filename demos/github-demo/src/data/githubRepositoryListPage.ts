import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { AsyncResult } from '@isograph/react';
import type { ReadonlyCell } from '@isograph/runtime';
import type { Root__ViewerRepositories__param } from '../__isograph/entities/Root/fields/ViewerRepositories/param_type';
import type { Async, Result } from '../__isograph/types';
import type { GithubNameWithOwner } from '../githubRoute';
import type { GithubNodeId, GithubStarCount } from '../githubViewScalars';
import type { GithubCursor } from '../loadGithubPaginationPage';

export const githubRepositoryPageSize = 18;

type SelectedData<T> = T extends Result<Async<infer Data>> ? Data : never;
export type ViewerRepositoriesSelection = SelectedData<
  ReturnType<Root__ViewerRepositories__param['data']['getUnsafe']>
>;
type RepositoryConnection =
  ViewerRepositoriesSelection['viewer']['repositories'];

export type GithubRepositoryListItem = {
  readonly id: GithubNodeId;
  readonly nameWithOwner: GithubNameWithOwner;
  readonly description: string | null;
  readonly starCount: GithubStarCount;
  readonly isPrivate: boolean;
};

export type GithubRepositoryListPage = {
  readonly edges: ReadonlyArray<GithubRepositoryListItem>;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly endCursor: GithubCursor | null;
  };
};

export type LoadGithubRepositoryPage = (
  first: number,
  after: GithubCursor | null,
) => ItemCleanupPair<ReadonlyCell<AsyncResult<GithubRepositoryListPage>>>;

export function projectGithubRepositoryListPage({
  nodes,
  pageInfo,
}: RepositoryConnection): GithubRepositoryListPage {
  const edges = (nodes.Some ?? []).flatMap(({ Some: node }) =>
    node == null
      ? []
      : [
          {
            id: node.id as GithubNodeId,
            nameWithOwner: node.nameWithOwner as GithubNameWithOwner,
            description: node.description.value ?? null,
            starCount: node.stargazerCount as GithubStarCount,
            isPrivate: node.isPrivate,
          },
        ],
  );
  const endCursor = (pageInfo.endCursor.value ?? null) as GithubCursor | null;
  return {
    edges,
    pageInfo: {
      endCursor,
      hasNextPage: endCursor != null && pageInfo.hasNextPage,
    },
  };
}
