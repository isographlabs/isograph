// The fields of `query_root` are fields of `Root`. A query of a nested `fn`
// finds the pet with the field `node` of `query_root`.
export const Page = iso(`
  field Root.Page {
    pet {
      name
      load: fn() => age
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
