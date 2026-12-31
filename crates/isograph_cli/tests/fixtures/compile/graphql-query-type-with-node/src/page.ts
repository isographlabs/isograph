// The query type implements `Node`, so the nested `fn` on its record sends a
// query with `node(id)`.
export const Page = iso(`
  field Root.Page {
    query {
      load: fn() => count
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
