// `Tree` selects itself on each friend, so no query can contain all the fields
// that it needs.
export const Tree = iso(`
  field Pet.Tree {
    name
    friend {
      when Some {
        Tree
      }
    }
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page(id: String) {
    pet(id) {
      Tree
    }
  }
`)(({ data }) => data);

iso(`fn(id: String) => Page(id)`);
