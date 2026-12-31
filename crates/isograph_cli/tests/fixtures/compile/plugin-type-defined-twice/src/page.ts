// The plugins and the project define the same types. A use of such a type has no
// error of its own.
iso(`struct Pet { name: String }`);
iso(`enum Mood { Happy }`);
export const Page = iso(`
  field Root.Page(pet: Pet, mood: Mood, toy: Toy, food: Food)
`)(read);
