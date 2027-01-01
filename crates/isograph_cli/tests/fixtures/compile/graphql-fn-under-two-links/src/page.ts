// The nested `fn` is on a friend of a friend. Its query finds this pet, and not
// the ones on the way to it.
export const Page = iso(`
  field Root.Page => Cell* {
    match pet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          match friend {
            Pending => {}
            Ready => match {
              Err => {}
              Ok => match {
                None => {}
                Some => {
                  match friend {
                    Pending => {}
                    Ready => match {
                      Err => {}
                      Ok => match {
                        None => {}
                        Some => {
                          load: fn() => name
                        }
                      }
                    }
                  }
                }
              }
            }
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
