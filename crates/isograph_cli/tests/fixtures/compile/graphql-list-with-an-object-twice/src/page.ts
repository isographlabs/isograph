// The server returns the same pet twice in one list. The page shows it twice.
export const Page = iso(`
  field Root.Page => {
    Cell* Result* Async* pets {
      id
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
