export const Page = iso(`
  field Root.Page(id: PetId) => {
    pet(id) { name, More }
  }
`)(read);
export const More = iso(`
  field Pet.More => {
    more: fn(count: Number) => friends(count) {
      name
      deeper: fn() => { name, More }
    }
  }
`)(read);
iso(`fn(id: PetId) => Page(id)`);
iso(`fn() => pet(PetId("p1")) { name }`);
iso(`fn(id: PetId, mood: Mood) => { pet(id) { name }, feel(mood) }`);
iso(`fn<T>(value: T) => echo<T>(value)`);
