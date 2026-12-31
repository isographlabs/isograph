// Two components select fields of one pet: `name` in both, `checkIns` with
// equal and with different arguments. `None` is left out of the request, so the
// server uses the default value.
export const PetCard = iso(`
  field Pet.PetCard {
    name
    checkIns(Option.Some(1), 0) {
      location
    }
    nickname(true)
  }
`)(({ data }) => data);

export const PetRow = iso(`
  field Pet.PetRow {
    name
    latest: checkIns(Option.Some(1), 0) {
      day
    }
    others: checkIns(Option.None, 1) {
      location
    }
    nickname(false)
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page {
    pet {
      PetCard
      PetRow
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
