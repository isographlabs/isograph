// A call of `loadMore` sends a query for the `age` of the pet. The query does
// not ask for the `name`, which the page already has.
export const PetCard = iso(`
  field Pet.PetCard => {
    name
    loadMore: fn() => {
      name
      age
    }
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page(id: String) => Cell* {
    match pet(id) {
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

iso(`fn(id: String) => Page(id)`);
