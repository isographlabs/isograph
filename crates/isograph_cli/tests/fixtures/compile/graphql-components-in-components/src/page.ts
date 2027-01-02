// Each component selects another component and fields of its own. The query has
// the fields of all of them, and `friend` once.
export const PetName = iso(`
  field Pet.PetName => {
    name
  }
`)(({ data }) => data);

export const PetCard = iso(`
  field Pet.PetCard => Cell* {
    PetName
    age
    match friend {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetName
          }
        }
      }
    }
  }
`)(({ data }) => data);

export const PetList = iso(`
  field Root.PetList => Cell* Result(*catch) Async(*await) {
    *catch *await pets {
      PetCard
      match friend {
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
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page => {
    PetList
    count
  }
`)(({ data }) => data);

iso(`fn() => Page`);
