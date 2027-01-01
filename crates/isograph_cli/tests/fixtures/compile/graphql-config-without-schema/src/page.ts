// The config of the plugin has no `schema`.
export const Page = iso(`
  field Root.Page => {
    count
  }
`)(({ data }) => data);

iso(`fn() => Page`);
