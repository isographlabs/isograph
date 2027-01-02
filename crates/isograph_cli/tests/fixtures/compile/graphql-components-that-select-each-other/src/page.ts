// `OwnerCard` selects `PetCard` and `PetCard` selects `OwnerCard`, so no query
// can contain all the fields that they need.
export const PetCard = iso(`
  field Pet.PetCard => Cell* {
    name
    match owner {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          OwnerCard
        }
      }
    }
  }
`)(({ data }): unknown => data);

export const OwnerCard = iso(`
  field Person.OwnerCard => {
    phone
    Cell* Result* Async* pets {
      PetCard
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
