// The fields of `query_root` are fields of `Root`. A query of a nested `fn`
// finds the pet with the field `node` of `query_root`. The `query` of the pet
// leads to the same record as `Root`, and its nested `fn` needs no `node`.
export const Page = iso(`
  field Root.Page => Cell* {
    version
    match pet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          name
          Result* Async* query {
            version
            loadCount: fn() => count
          }
          load: fn() => age
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
