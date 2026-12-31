// The page shows the fields that `when` and `match` select on a pet that the
// server has and on one that it does not have.
export const PetCard = iso(`
  field Pet.PetCard {
    name
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page {
    when: pet("1") {
      when Some {
        PetCard
        friend {
          when Some {
            age
            friend {
              pet: when Some {
                name
              }
            }
          }
        }
      }
    }
    whenNone: pet("9") {
      when Some {
        PetCard
      }
      none: when None {}
    }
    matched: match pet("1") {
      None => {}
      Some => {
        PetCard
        age
      }
    }
    matchedNone: match pet("9") {
      None => {}
      Some => {
        PetCard
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
