// Go to Definition opens the place in `@source`.
export const Page = iso(`
  field Root.Page => {
    pet { name, age }
    show(Mood.Happy)
  }
`)(read);
iso(`fn() => Page`);
