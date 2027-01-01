export const Page = iso(`
  field Root.Page => {
    pet {
      name
      years: age
      owner {
        name
      }
    }
    whole: pet
  }
`)(read);
iso(`fn() => Page`);
