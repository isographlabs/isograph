import { iso } from '../__isograph/iso';
import { githubSelectedData } from './githubSelectedData';

export const RepositoryPeople = iso(`
  field Root.RepositoryPeople(
    owner: String
    name: String
    first: Number
    after: Option<String>
  ) => Cell* Result* Async* {
    repository(Option.Some(true), name, owner) {
      when Some {
        items: assignableUsers(
          after
          Option.None
          Option.Some(first)
          Option.None
          Option.None
        ) {
          nodes {
            when Some {
              when Some {
                id
                login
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

export const githubRepositoryPeople = iso(
  `
    fn(
      owner: String
      name: String
      first: Number
      after: Option<String>
    ) => RepositoryPeople(owner, name, first, after)
  `,
);
