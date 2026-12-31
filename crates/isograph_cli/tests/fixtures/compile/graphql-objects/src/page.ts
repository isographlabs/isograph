// The page shows the `id` and the `name` of the pets of a field in each form
// that the plugin supports: `T!`, `T` and `[T!]!`.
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
