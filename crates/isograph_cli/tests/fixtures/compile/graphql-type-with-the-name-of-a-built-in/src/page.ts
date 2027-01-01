// Isograph has types with the names of these types of the schema already.
export const Page = iso(`
  field Root.Page => {
    count
  }
`)(({ data }) => data);

iso(`fn() => Page`);
