// The config of the plugin has a key that does not exist.
export const Page = iso(`
  field Root.Page => {
    count
  }
`)(({ data }) => data);

iso(`fn() => Page`);
