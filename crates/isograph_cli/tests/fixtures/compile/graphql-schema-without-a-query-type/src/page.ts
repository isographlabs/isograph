// The schema has no query type, so `Root` has no field of the schema.
export const Page = iso(`
  field Root.Page => {
    pet {
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
