// The component is on `Option<Pet>`, and not on `Pet`, so it decides what to
// show if there is no pet.
export const PetOrNothing = iso(`
  field Option<Pet>.PetOrNothing => {
    when Some {
      name
    }
  }
`)(({ data }) => data);

export const Page = iso(`
  field Root.Page => Cell* {
    match pet("1") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          PetOrNothing
        }
      }
    }
    nothing: match pet("9") {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          PetOrNothing
        }
      }
    }
  }
`)(({ data }) => data);

iso(`fn() => Page`);
