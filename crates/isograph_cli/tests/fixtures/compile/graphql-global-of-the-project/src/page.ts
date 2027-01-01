// The project uses the name of a global of the plugin for a global with another
// type.
export const Page = iso(`
  field Root.Page(graphqlStore: String @global) => {
    count
  }
`)(({ data }) => data);

iso(`fn() => Page`);
