// The server returns the same pet twice in one list. The page shows it twice.
export const Page = iso(`
  field Root.Page => {
    pets {
      id
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
