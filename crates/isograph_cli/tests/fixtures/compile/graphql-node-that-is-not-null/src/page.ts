// A call of `load` sends a query for the `age`.
export const Page = iso(`
  field Root.Page {
    pet {
      load: fn() => age
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
