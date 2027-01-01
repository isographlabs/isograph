// Each selection has a type that the plugin does not support, and an error with
// that type.
export const Page = iso(`
  field Root.Page {
    time
    timeOrNull
    times
    node
    nodeOrNull
    nodes
    unknown
  }
`)(({ data }) => data);

iso(`fn() => Page`);
