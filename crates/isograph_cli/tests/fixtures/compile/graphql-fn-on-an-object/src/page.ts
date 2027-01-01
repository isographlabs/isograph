// Each nested `fn` on the pet sends a query with `node(id)`. `loadAge` has
// nothing that the page selects too, and `loadCard` leads to a component.
// `loadName` and `loadId` send nothing, because the page has the `name`, and
// every record has the `id`.
export const PetCard = iso(`
  field Pet.PetCard => {
    name
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page(id: String) => Cell* {
    match pet(id) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            name
            loadAge: fn() => age
            loadCard: fn() => PetCard
            loadName: fn() => name
            loadId: fn() => id
          }
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn(id: String) => Page(id)`);
