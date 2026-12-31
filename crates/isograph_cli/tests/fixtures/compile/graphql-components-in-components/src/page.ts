// Each component selects another component and fields of its own. The query has
// the fields of all of them, and `friend` once.
export const PetName = iso(`
  field Pet.PetName {
    name
  }
`)(({ data }) => data);

export const PetCard = iso(`
  field Pet.PetCard {
    PetName
    age
    friend {
      when Some {
        PetName
      }
    }
  }
`)(({ data }) => data);

export const PetList = iso(`
  field Root.PetList {
    pets {
      PetCard
      friend {
        when Some {
          age
        }
      }
    }
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page {
    PetList
    count
  }
`)(({ data }) => data);

iso(`fn() => Page`);
