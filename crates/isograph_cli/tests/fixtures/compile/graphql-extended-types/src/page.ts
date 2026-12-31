// The page selects fields that `schema.graphql` and `pets.graphql` add to
// types, and a type that only `pets.graphql` has. `Pet` implements `Node` in an
// extension, so the call of `load` sends a query.
export const Page = iso(`
  field Root.Page {
    version
    pet {
      name
      owner {
        phone
      }
      load: fn() => age
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
