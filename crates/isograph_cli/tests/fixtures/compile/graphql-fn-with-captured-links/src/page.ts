// `loadSame` sends nothing, because the page selects the same fields of the
// same friends. The queries of the other two have the `name` again, because
// they select other fields or other friends.
export const Page = iso(`
  field Root.Page => Cell* {
    match pet("1") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            Result* Async* friends(1, 0) {
              name
            }
            loadSame: fn() => Cell* Result* Async* friends(1, 0) {
              name
            }
            loadMore: fn() => Cell* Result* Async* friends(1, 0) {
              name
              age
            }
            loadOther: fn(skip: Number) => Cell* Result* Async* friends(1, skip) {
              name
            }
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
