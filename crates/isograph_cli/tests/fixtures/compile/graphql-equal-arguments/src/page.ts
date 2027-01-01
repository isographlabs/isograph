// `one` and `two` share a field of the query. So do `other` and nothing else.
// `first` and `second` are two fields of the query, because the compiler does
// not know that their arguments are equal, but one value in the store.
export const Page = iso(`
  field Root.Page(a: String, b: String) => Cell* {
    one: match pet("1") {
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
    two: match pet("1") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            age
          }
        }
      }
    }
    other: match pet("2") {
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
    first: match pet(a) {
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
    second: match pet(b) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            age
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn(a: String, b: String) => Page(a, b)`);
