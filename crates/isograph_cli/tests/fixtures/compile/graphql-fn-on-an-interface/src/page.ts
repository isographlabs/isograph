// A call of `load` sends a query for the object of the variant, a `User` or a
// `Bot`. `Actor` has no field `id`, so the query has it in each fragment.
export const Page = iso(`
  field Root.Page {
    viewer {
      load: fn() => {
        login
        when User {
          name
        }
      }
    }
  }
`)(({ data }) => data);

// `Query` is a `Node` too, but `node(id)` does not have to find it.
export const NodePage = iso(`
  field Root.NodePage {
    node("1") {
      when Some {
        load: fn() => {
          when User {
            name
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
iso(`fn() => NodePage`);
