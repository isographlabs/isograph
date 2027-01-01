// A call of a nested `fn` on `Root` sends a query for its fields, except for
// the `count`, which the page has already. `loadCount` therefore sends nothing.
export const Page = iso(`
  field Root.Page => {
    count
    loadPet: fn(id: String) => Cell* {
      count
      match pet(id) {
        Pending => {}
        Ready => match {
          Err => {}
          Ok => match {
            None => {}
            Some => {
              name
            }
          }
        }
      }
    }
    loadCount: fn() => count
  }
`)(({ data }) => data);

iso(`fn() => Page`);
