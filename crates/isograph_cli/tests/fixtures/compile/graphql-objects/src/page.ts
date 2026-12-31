// The page shows the `id` and the `name` of the pets of a field with the type
// `Pet!`, `Pet` or `[Pet!]!`.
export const Page = iso(`
  field Root.Page {
    pet {
      id
      name
    }
    somePet {
      when Some {
        id
        name
      }
    }
    noPet {
      when Some {
        id
        name
      }
    }
    pets {
      id
      name
    }
    noPets {
      id
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
