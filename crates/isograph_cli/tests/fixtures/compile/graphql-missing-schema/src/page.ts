// The file in `schema` does not exist.
export const Page = iso(`
  field Root.Page => {
    count
  }
`)(({ data }) => data);

iso(`fn() => Page`);
