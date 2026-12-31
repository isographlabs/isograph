// The fields of `query_root` are fields of `Root`. A query of a nested `fn`
// finds the pet with the field `node` of `query_root`. A link to `query_root`
// leads to `__ROOT`, and one to the ordinary type `Query` does not.
export const Page = iso(`
  field Root.Page {
    pet {
      name
      load: fn() => age
    }
    root {
      pet {
        name
      }
    }
    queries {
      text
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
