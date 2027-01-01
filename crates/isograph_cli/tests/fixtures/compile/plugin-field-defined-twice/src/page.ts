// A field has two definitions if a record can have both. The field with the
// type parameter is on every type.
iso(`struct Owner { name: String, pet: Pet }`);
export const pet = iso(`field Root.pet to Pet`)(read);
export const twice = iso(`field Root.twice`)(read);
export const ofBoth = iso(`field Pet.ofBoth`)(read);
export const onEvery = iso(`field<T> T.onEvery`)(read);
export const onString = iso(`field String.onString`)(read);
export const size = iso(`field Array<Pet>.size`)(read);
export const color = iso(`field Pet.color`)(read);
export const Sound = iso(`field Pet.Sound`)(read);
export const Page = iso(`
  field Root.Page => {
    pet { name, onEvery, ofBoth, color }
    twice
    toy
  }
`)(read);
