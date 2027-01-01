// A call of `loadMore` needs the `age` of the pet. `Pet` does not implement
// `Node`, so no query can ask for it with `node(id)`.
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
