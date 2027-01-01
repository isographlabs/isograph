// Each call of `loadCard` loads the card of one more friend, until a pet has no
// friend.
export const PetCard = iso(`
  field Pet.PetCard => Cell* {
    name
    match friend {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            id
            loadCard: fn() => PetCard
          }
        }
      }
    }
  }
`)(({ data }): unknown => data);

export const Page = iso(`
  field Root.Page => Cell* {
    match pet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          PetCard
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
