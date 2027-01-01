// The query has `login` once for each link, and `User__name` in a fragment. A
// field of the project on the interface receives the value of the enum.
export const Greeting = iso(`
  field Actor.Greeting {
    login
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page {
    viewer {
      when Some {
        Greeting
        followers {
          login
        }
        when User {
          name
        }
      }
    }
  }
`)(({ data }) => data);

// `Node` has the field `id`, so no fragment has it.
export const NodePage = iso(`
  field Root.NodePage {
    node("1") {
      when Some {
        id
        when User {
          name
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
iso(`fn() => NodePage`);
