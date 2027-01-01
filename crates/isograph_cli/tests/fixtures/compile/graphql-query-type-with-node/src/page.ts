// The query type implements `Node`. A call of `load` still sends a query for the
// field of the query type and not one with `node(id)`, because the store has the
// query type with the ID `__ROOT`.
export const Page = iso(`
  field Root.Page {
    query {
      load: fn() => count
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
