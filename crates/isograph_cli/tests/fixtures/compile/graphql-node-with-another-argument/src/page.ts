// `node` has other arguments, which a query can leave out.
export const Page = iso(`
  field Root.Page {
    pet {
      load: fn() => age
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
