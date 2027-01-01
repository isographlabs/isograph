// The app passes each global in the first argument of the entrypoint. A nested
// `fn` uses it again.
export const Page = iso(`
  field Root.Page(size: Number @global) => {
    pet("p1") { name, sound(3) }
    clock
    later: fn(id: String) => pet(id) { name }
  }
`)(read);
iso(`fn() => Page`);
iso(`fn() => clock`);
