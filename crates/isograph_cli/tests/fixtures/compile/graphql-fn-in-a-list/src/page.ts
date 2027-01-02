// The nested `fn` of each pet in the list sends a query of its own.
export const PetCard = iso(`
  field Pet.PetCard => {
    name
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page => {
    Cell* Result* Async* pets {
      loadCard: fn() => PetCard
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
