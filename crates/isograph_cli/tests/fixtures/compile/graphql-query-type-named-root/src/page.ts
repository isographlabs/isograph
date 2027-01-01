// The query type of the schema has the name that Isograph uses for it.
export const Page = iso(`
  field Root.Page => {
    count
  }
`)(({ data }) => data);

iso(`fn() => Page`);
