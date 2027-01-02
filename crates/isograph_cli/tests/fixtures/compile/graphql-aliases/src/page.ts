// Each kind of selection has an alias. The query does not have it.
export const PetCard = iso(`
  field Pet.PetCard => {
    petName: name
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page => Cell* {
    total: count
    one: pet("1") {
      ready: when Ready {
        ok: when Ok {
          pet: when Some {
            number: id
            Card: PetCard
            loadYears: fn() => {
              years: age
            }
          }
        }
      }
    }
    all: Result* Async* pets {
      Card: PetCard
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
