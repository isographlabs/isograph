import { iso } from '../__isograph/iso';
import { githubSelectedData } from './githubSelectedData';

export const PullRequestDetail = iso(`
  field Root.PullRequestDetail(
    owner: String
    name: String
    number: Number
  ) => Cell* Result* Async* {
    repository(Option.Some(true), name, owner) {
      when Some {
        pullRequest(number) {
          when Some {
            id
            number
            title
            body
            closed
            merged
            isDraft
            comments(
              Option.None
              Option.None
              Option.Some(20)
              Option.None
              Option.None
            ) {
              match nodes {
                None => {}
                Some => {
                  when Some {
                    id
                    body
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
    }
  }
`)(githubSelectedData);

export const githubPullRequest = iso(
  `
    fn(owner: String, name: String, number: Number) => PullRequestDetail(
      owner
      name
      number
    )
  `,
);

export const PullRequestComments = iso(`
  field Root.PullRequestComments(
    owner: String
    name: String
    number: Number
    first: Number
    after: Option<String>
  ) => Cell* Result* Async* {
    repository(Option.Some(true), name, owner) {
      when Some {
        discussion: pullRequest(number) {
          when Some {
            comments(
              after
              Option.None
              Option.Some(first)
              Option.None
              Option.None
            ) {
              match nodes {
                None => {}
                Some => {
                  when Some {
                    id
                    body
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
    }
  }
`)(githubSelectedData);

export const githubPullRequestComments = iso(
  `
    fn(
      owner: String
      name: String
      number: Number
      first: Number
      after: Option<String>
    ) => PullRequestComments(owner, name, number, first, after)
  `,
);
