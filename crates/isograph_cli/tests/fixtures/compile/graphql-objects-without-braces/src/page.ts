// A selection of an object without braces is its record, which has only the
// `id`. The page also selects the `name` of one of them. The value of an object
// without an ID is the ID that the store makes for it.
export const Page = iso(`
  field Root.Page => {
    pet
    somePet
    noPet
    pets
    noPets
    stats
    noStats
    withBraces: Cell* Result* Async* pets {
      name
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
