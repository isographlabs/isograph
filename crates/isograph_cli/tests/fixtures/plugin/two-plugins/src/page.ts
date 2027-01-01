export const Page = iso(`
  field Root.Page => {
    pet {
      name
      owner { name, pets { log }, greet(Mood.Happy) }
      sound
      mood { text }
    }
    copy { log }
  }
`)(read);
iso(`fn() => Page`);
