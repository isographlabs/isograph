// The step `all` is in each entrypoint and in the nested `fn`.
export const Page = iso(`
  field Root.Page {
    pet("p1") { More }
  }
`)(read);
export const More = iso(`field Pet.More { more: fn() => { sound } }`)(read);
iso(`fn() => Page`);
iso(`fn() => clock`);
