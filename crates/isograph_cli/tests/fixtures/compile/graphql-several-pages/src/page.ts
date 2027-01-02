// The first two pages have the same list of pets, with different fields of each
// pet. The page of a pet shares the `name` with the first one. The tests in
// `demos/pets/test/graphqlPages.test.ts` open several pages with one store.
export const PetCard = iso(`
  field Pet.PetCard => {
    name
  }
`)(({ data }) => data);

export const HomePage = iso(`
  field Root.HomePage => {
    Cell* Async* Result* pets {
      id
      PetCard
    }
  }
`)(({ data }) => data);

export const AgePage = iso(`
  field Root.AgePage => {
    Cell* Async(*await) Result(*catch) *catch *await pets {
      id
      age
    }
  }
`)(({ data }) => data);

export const PetPage = iso(`
  field Root.PetPage(id: String) => Cell* {
    match pet(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            PetCard
            match friend {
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
            loadAge: fn() => age
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => HomePage`);

iso(`fn() => AgePage`);

iso(`fn(id: String) => PetPage(id)`);
