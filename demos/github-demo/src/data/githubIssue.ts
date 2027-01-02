import { iso } from '../__isograph/iso';
import { githubSelectedData } from './githubSelectedData';

export const IssueDetail = iso(`
  field Root.IssueDetail(
    owner: String
    name: String
    number: Number
  ) => Cell* Result* Async* {
    repository(Option.Some(true), name, owner) {
      when Some {
        issue(number) {
          when Some {
            id
            number
            title
            body
            closed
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

export const githubIssue = iso(
  `
    fn(owner: String, name: String, number: Number) => IssueDetail(
      owner
      name
      number
    )
  `,
);

export const IssueComments = iso(`
  field Root.IssueComments(
    owner: String
    name: String
    number: Number
    first: Number
    after: Option<String>
  ) => Cell* Result* Async* {
    repository(Option.Some(true), name, owner) {
      when Some {
        discussion: issue(number) {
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

export const githubIssueComments = iso(
  `
    fn(
      owner: String
      name: String
      number: Number
      first: Number
      after: Option<String>
    ) => IssueComments(owner, name, number, first, after)
  `,
);
