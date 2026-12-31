// The component is on `Option<Pet>`, and not on `Pet`, so it decides what to
// show if there is no pet.
export const PetOrNothing = iso(`
  field Option<Pet>.PetOrNothing {
    when Some {
      name
    }
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page {
    pet("1") {
      PetOrNothing
    }
    nothing: pet("9") {
      PetOrNothing
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
