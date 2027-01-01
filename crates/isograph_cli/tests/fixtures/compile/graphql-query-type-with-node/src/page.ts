// The query type implements `Node`, so the nested `fn` on its record sends a
// query with `node(id)`.
export const Page = iso(`
  field Root.Page => Cell* {
    match query {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          load: fn() => count
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
