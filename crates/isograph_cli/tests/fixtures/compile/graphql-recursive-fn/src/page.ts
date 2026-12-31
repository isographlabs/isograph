// Each call of `loadCard` loads the card of one more friend, until a pet has no
// friend.
export const PetCard = iso(`
  field Pet.PetCard {
    name
    friend {
      when Some {
        id
        loadCard: fn() => PetCard
      }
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
