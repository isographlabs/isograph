// The query type has an `id`, so it is also a type with a record. `query` leads
// to such a record, and the store keeps its fields apart from those of `Root`.
export const Page = iso(`
  field Root.Page => Cell* {
    id
    version
    match query {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          id
          version
          match query {
            Pending => {}
            Ready => match {
              Err => {}
              Ok => {
                version
              }
            }
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
