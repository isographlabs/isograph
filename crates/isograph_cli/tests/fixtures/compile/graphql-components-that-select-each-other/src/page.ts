// `OwnerCard` selects `PetCard` and `PetCard` selects `OwnerCard`. The query
// ends where `PetCard` would be inside of itself.
export const PetCard = iso(`
  field Pet.PetCard {
    name
    owner {
      OwnerCard
    }
  }
`)(({ data }): unknown => data);

export const OwnerCard = iso(`
  field Person.OwnerCard {
    phone
    pets {
      PetCard
    }
  }
`)(({ data }): unknown => data);

export const Page = iso(`
  field Root.Page {
    pet {
      PetCard
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
