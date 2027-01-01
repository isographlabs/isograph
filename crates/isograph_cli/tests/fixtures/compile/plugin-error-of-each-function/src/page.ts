// Each error of the plugins appears once, at its place, and the literals are
// still checked. No literal has an error because of a name with an error.
export const Page = iso(`
  field Root.Page(toy: Toy) => {
    pet { name, missing }
    again: pet { name }
    toy { name }
  }
`)(read);
export const Card = iso(`field Toy.Card => { name, wrong }`)(read);
export const Wrong = iso(`field Root.Wrong => { fine, missing }`)(read);
iso(`fn() => fine`);
