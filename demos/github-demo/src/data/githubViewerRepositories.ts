import { iso } from '../__isograph/iso';
import type { GithubGlobals } from '../loadGithubEntrypoint';
import {
  githubCursorOption,
  loadGithubPaginationPage,
  type GithubCursor,
} from '../loadGithubPaginationPage';
import {
  projectGithubRepositoryListPage,
  type ViewerRepositoriesSelection,
} from './githubRepositoryListPage';
import { githubSelectedData } from './githubSelectedData';

export const ViewerRepositories = iso(`
  field Root.ViewerRepositories(
    first: Number
    after: Option<String>
  ) => Cell* Result* Async* {
    viewer {
      repositories(
        Option.None
        after
        Option.None
        Option.Some(first)
        Option.None
        Option.None
        Option.None
        Option.None
        Option.None
        Option.Some(
          RepositoryOrder {
            direction: OrderDirection.DESC
            field: RepositoryOrderField.PUSHED_AT
          }
        )
        Option.Some(
          [
            Option.Some(RepositoryAffiliation.OWNER)
            Option.Some(RepositoryAffiliation.COLLABORATOR)
            Option.Some(RepositoryAffiliation.ORGANIZATION_MEMBER)
          ]
        )
        Option.None
        Option.None
      ) {
        nodes {
          when Some {
            when Some {
              id
              nameWithOwner
              description
              stargazerCount
              isPrivate
            }
          }
        }
        pageInfo {
          hasNextPage
          endCursor
        }
      }
    }
  }
`)(githubSelectedData);

export const githubViewerRepositories = iso(`
  fn(first: Number, after: Option<String>) => ViewerRepositories(first, after)
`);

function projectViewerRepositories({ viewer }: ViewerRepositoriesSelection) {
  return projectGithubRepositoryListPage(viewer.repositories);
}

export function loadViewerRepositories(
  globals: GithubGlobals,
  first: number,
  after: GithubCursor | null,
) {
  return loadGithubPaginationPage(
    globals,
    githubViewerRepositories,
    projectViewerRepositories,
    first,
    githubCursorOption(after),
  );
}
