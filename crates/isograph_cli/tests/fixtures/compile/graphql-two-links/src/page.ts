// The pet is also one of the pets of its owner. The page selects other fields
// of it there, and both have the value of the one pet in the store.
export const Page = iso(`
  field Root.Page {
    pet {
      name
      owner {
        phone
        pets {
          id
          age
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
