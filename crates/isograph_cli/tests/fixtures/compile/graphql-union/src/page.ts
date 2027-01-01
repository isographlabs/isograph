// The query has a fragment for each type. `name` is `String!` in one of them
// and `String` in another, so each fragment has its own keys in the response.
export const Page = iso(`
  field Root.Page {
    search("a") {
      when Pet {
        name
      }
      when Clinic {
        name
      }
      when Advertisement {
        text
      }
    }
  }
`)(({ data }) => data);

// Without a `when`, a type has only its `id`, and no fragment if it has none.
export const Names = iso(`
  field Root.Names {
    search("a") {
      when Pet {
        name
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
iso(`fn() => Names`);
