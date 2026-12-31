// `node` returns `Node!` and not `Node`.
export const Page = iso(`
  field Root.Page {
    pet {
      load: fn() => age
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
