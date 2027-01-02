import { mapCell, type ReadonlyCell } from '@isograph/runtime';
import type { AsyncResult } from '@isograph/react';
import type { Async, Result } from '../__isograph/types';
import {
  githubHref,
  githubFullNameHref,
  githubProfileHref,
  type GithubLogin,
  type GithubNameWithOwner,
  type GithubNumber,
  type GithubRepositoryName,
  type GithubHref,
} from '../githubRoute';
import type { GithubNodeId } from '../githubViewScalars';
import {
  loadGithubPaginationPage,
  githubCursorOption,
  type GithubCursor,
} from '../loadGithubPaginationPage';
import type { GithubGlobals } from '../loadGithubEntrypoint';
import {
  githubRepositoryPulls,
  type RepositoryPulls,
} from './githubRepositoryPulls';
import {
  githubRepositoryPeople,
  type RepositoryPeople,
} from './githubRepositoryPeople';

type SectionKind = 'GithubRoute.Pulls' | 'GithubRoute.People';
type ReadySelection<T> =
  T extends ReadonlyCell<Result<Async<infer S>>> ? S : never;
type SectionSelection = ReadySelection<
  ReturnType<typeof RepositoryPulls | typeof RepositoryPeople>
>;
export type GithubSectionRow = {
  readonly id: GithubNodeId;
  readonly href: GithubHref;
  readonly title: string;
  readonly detail: string;
};
export type GithubSectionPage = {
  readonly edges: ReadonlyArray<GithubSectionRow>;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly endCursor: GithubCursor | null;
  };
};
export const githubSectionPageSize = 30;

function sectionPage(
  name: GithubNameWithOwner,
  selection: SectionSelection,
): GithubSectionPage | null {
  const items = selection.repository.Some?.items;
  if (items == null) return null;
  const { hasNextPage, endCursor } = items.pageInfo;
  if (hasNextPage && endCursor.value == null) return null;
  const edges: GithubSectionRow[] = [];
  for (const item of items.nodes.Some ?? []) {
    const node = item.Some;
    if (node == null) continue;
    const id = node.id as GithubNodeId;
    if ('login' in node) {
      edges.push({
        id,
        href: githubProfileHref(node.login as GithubLogin),
        title: node.login,
        detail: '',
      });
    } else {
      const state = node.merged
        ? 'Merged'
        : node.closed
          ? 'Closed'
          : node.isDraft
            ? 'Draft'
            : 'Open';
      edges.push({
        id,
        href: githubHref(
          `${githubFullNameHref(name)}/pull/${node.number as GithubNumber}`,
        ),
        title: node.title,
        detail: `#${node.number} · ${state}`,
      });
    }
  }
  return {
    edges,
    pageInfo: {
      hasNextPage,
      endCursor: endCursor.value as GithubCursor | null,
    },
  };
}

function loadSectionPage(
  globals: GithubGlobals,
  owner: GithubLogin,
  name: GithubRepositoryName,
  nameWithOwner: GithubNameWithOwner,
  kind: SectionKind,
  first: number,
  after: GithubCursor | null,
) {
  const cursor = githubCursorOption(after);
  const project = sectionPage.bind(null, nameWithOwner);
  if (kind === 'GithubRoute.People')
    return loadGithubPaginationPage(
      globals,
      githubRepositoryPeople,
      project,
      owner,
      name,
      first,
      cursor,
    );
  return loadGithubPaginationPage(
    globals,
    githubRepositoryPulls,
    project,
    owner,
    name,
    first,
    cursor,
  );
}

function failed(page: AsyncResult<GithubSectionPage>) {
  return page.kind === 'Async.Ready' && page.value.kind === 'Result.Err';
}

export function loadGithubRepositorySection(
  globals: GithubGlobals,
  owner: GithubLogin,
  name: GithubRepositoryName,
  kind: SectionKind,
) {
  const nameWithOwner = `${owner}/${name}` as GithubNameWithOwner;
  const loadPage = loadSectionPage.bind(
    null,
    globals,
    owner,
    name,
    nameWithOwner,
    kind,
  );
  const result = loadPage(githubSectionPageSize, null);
  return {
    kind: 'GithubDestination.RepositorySection',
    route: { kind, owner, name },
    nameWithOwner,
    loadPage,
    result,
    requestFailed: mapCell(result[0], failed),
    sources: {
      request:
        kind === 'GithubRoute.People'
          ? new URL(
              '../__isograph/plugins/graphql/requests/Query_e7ce5178035c8b1d.ts',
              import.meta.url,
            )
          : new URL(
              '../__isograph/plugins/graphql/requests/Query_60680a73916e05b4.ts',
              import.meta.url,
            ),
      view: new URL(
        '../GithubRepositorySectionDestination.tsx',
        import.meta.url,
      ),
    },
  } as const;
}
