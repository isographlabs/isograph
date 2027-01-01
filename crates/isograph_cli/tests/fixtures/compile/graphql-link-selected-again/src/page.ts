// A call of `more` sends a query for the `age` of the pet. The query does not
// ask for the `name`, which the page already has.
export const Page = iso(`
  field Root.Page(id: String) => Cell* {
    match pet(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          name
        }
      }
    }
    more: fn() => Cell* {
      match pet(id) {
        Pending => {}
        Ready => match {
          Err => {}
          Ok => {
            name
            age
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn(id: String) => Page(id)`);
