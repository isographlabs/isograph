// The plugin explains why it does not support a name. Each literal with the
// name has the message, in place of "is not defined".
export const Page = iso(`
  field Root.Page(toy: Toy) => {
    pet { name, sound }
    pet2: pet { name }
    food
    every
  }
`)(read);
export const Card = iso(`field Toy.Card => { name }`)(read);
export const show = iso(`field Root.show(toys: Array<Toy>) to Option<Toy>`)(read);
iso(`fn(toy: Toy) => Page(toy)`);
