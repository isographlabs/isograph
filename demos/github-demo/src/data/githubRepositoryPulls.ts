import { iso } from '../__isograph/iso';
import { githubSelectedData } from './githubSelectedData';

export const RepositoryPulls = iso(`
  field Root.RepositoryPulls(
    owner: String
    name: String
    first: Number
    after: Option<String>
  ) => Cell* Result* Async* {
    repository(Option.Some(true), name, owner) {
      when Some {
        items: pullRequests(
          after
          Option.None
          Option.None
          Option.Some(first)
          Option.None
          Option.None
          Option.None
          Option.None
          Option.None
        ) {
          nodes {
            when Some {
              when Some {
                id
                number
                title
                closed
                merged
                isDraft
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
  }
`)(githubSelectedData);

export const githubRepositoryPulls = iso(
  `
    fn(
      owner: String
      name: String
      first: Number
      after: Option<String>
    ) => RepositoryPulls(owner, name, first, after)
  `,
);
