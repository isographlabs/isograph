// The nested `fn` is on a user and on the query object. The query object has no
// ID in the store, so a call on it sends the query without `node(id)`.
export const Loader = iso(`
  field Node.Loader {
    load: fn() => {
      when User {
        name
      }
      when Query {
        version
      }
    }
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page {
    query: node("2") {
      when Some {
        Loader
      }
    }
    user: node("1") {
      when Some {
        Loader
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
