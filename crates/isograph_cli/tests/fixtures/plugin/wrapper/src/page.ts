export const Page = iso(`
  field Root.Page(id: PetId) => {
    first: pet(id) { id { text } }
    second: pet(PetId("p2")) { id }
    names(Names(["Kiki", "Rezor"]))
    find(Search(Filter { name: "Kiki" }))
  }
`)(read);
iso(`fn(id: PetId) => Page(id)`);
