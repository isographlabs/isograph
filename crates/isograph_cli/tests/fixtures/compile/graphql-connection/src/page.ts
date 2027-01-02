// A connection and its `pageInfo` have no ID. The store has one of each for each
// pet and for each set of arguments.
export const Page = iso(`
  field Root.Page => Cell* Result* Async* {
    makayla: pet("1") {
      first: friends(2, Option.None) {
        nodes {
          when Some {
            when Some {
              name
            }
          }
        }
        pageInfo {
          hasNextPage
          endCursor
        }
      }
      next: friends(2, Option.Some("2")) {
        nodes {
          when Some {
            when Some {
              name
            }
          }
        }
        pageInfo {
          hasNextPage
        }
      }
    }
    mimi: pet("2") {
      friends(2, Option.None) {
        pageInfo {
          hasNextPage
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
