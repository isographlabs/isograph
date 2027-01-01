export const Page = iso(`
  field Root.Page => {
    timer
    pet { name, sound }
    pets { log }
    log
  }
`)(read);
iso(`fn() => Page`);
