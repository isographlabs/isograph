// Two components select fields of one pet: `name` in both, `checkIns` with
// equal and with different arguments. `None` is sent as `null`, so the server
// does not use the default value.
export const PetCard = iso(`
  field Pet.PetCard => {
    name
    Cell* Result* Async* checkIns(Option.Some(1), 0) {
      location
    }
    nickname(true)
  }
`)(({ data }) => data);

export const PetRow = iso(`
  field Pet.PetRow => {
    name
    latest: Cell* Result* Async* checkIns(Option.Some(1), 0) {
      day
    }
    others: Cell* Result* Async* checkIns(Option.None, 1) {
      location
    }
    nickname(false)
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page => Cell* {
    match pet {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          PetCard
          PetRow
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
