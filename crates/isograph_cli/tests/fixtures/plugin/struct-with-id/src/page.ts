// The function of each field receives the value of the `@id` as `self`.
export const Card = iso(`field Pet.Card => { id, name, greet }`)(read);
export const Page = iso(`
  field Root.Page => {
    pet { Card }
    cow { number { value }, milk }
    owner { phone, call }
  }
`)(read);
iso(`fn() => Page`);
