// The page shows the `id` and the `name` of the pets of fields with the types
// `T!`, `T` and `[T!]!`.
export const Page = iso(`
  field Root.Page => Cell* {
    match pet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          id
          name
        }
      }
    }
    match somePet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            id
            name
          }
        }
      }
    }
    match noPet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            id
            name
          }
        }
      }
    }
    Result* Async* pets {
      id
      name
    }
    Result* Async* noPets {
      id
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
