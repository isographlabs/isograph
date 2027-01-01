// The query type implements `Node`, but the store has it with the ID `__ROOT`.
// `node(id)` cannot find it, so a call of `load` sends no query.
export const Page = iso(`
  field Root.Page {
    query {
      load: fn() => count
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
