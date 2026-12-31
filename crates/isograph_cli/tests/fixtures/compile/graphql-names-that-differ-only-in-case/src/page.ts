// GraphQL allows these names, and Isograph does not.
export const Page = iso(`
  field Root.Page {
    pet {
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
