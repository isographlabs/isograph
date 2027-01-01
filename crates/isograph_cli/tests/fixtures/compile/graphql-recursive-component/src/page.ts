// `Tree` selects itself on each friend, so no query can contain all the fields
// that it needs.
export const Tree = iso(`
  field Pet.Tree => Cell* {
    name
    match friend {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            Tree
          }
        }
      }
    }
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page(id: String) => Cell* {
    match pet(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          Tree
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn(id: String) => Page(id)`);
