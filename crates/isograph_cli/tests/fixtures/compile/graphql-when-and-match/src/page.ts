// The page shows the fields that `when` and `match` select on a pet that the
// server has and on one that it does not have.
export const PetCard = iso(`
  field Pet.PetCard => {
    name
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page => Cell* {
    when: pet("1") {
      when Ready {
        when Ok {
          when Some {
            PetCard
            friend {
              when Ready {
                when Ok {
                  when Some {
                    age
                    friend {
                      when Ready {
                        when Ok {
                          pet: when Some {
                            name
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
    whenNone: pet("9") {
      pending: when Pending {}
      when Ready {
        when Ok {
          when Some {
            PetCard
          }
          none: when None {}
        }
      }
    }
    matched: match pet("1") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
            age
          }
        }
      }
    }
    matchedNone: match pet("9") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
