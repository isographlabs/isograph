// The fields of `query_root` are fields of `Root`. A query of a nested `fn`
// finds the pet with the field `node` of `query_root`.
export const Page = iso(`
  field Root.Page => Cell* {
    match pet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          name
          load: fn() => age
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
