// The page shows the `name` of the pet and of each friend that `Tree` reaches.
// Queries ask for all of them.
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
