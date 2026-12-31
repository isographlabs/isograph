// `node` returns `Node!` and not `Node`, so the plugin cannot use it, and no
// query asks for the `age`.
export const Page = iso(`
  field Root.Page {
    pet {
      load: fn() => age
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
