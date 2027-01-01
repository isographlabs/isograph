// Each kind of a definition has a description here, and `Plain` has none.
export const Page = iso(`
  field Root.Page(name: String) => {
    pet(name, 3) {
      id
      name
      plain { value }
      match mood {
        Happy => {}
        Hungry => {}
      }
    }
    voice
    log
    show(Mood.Happy, PetId("p1"), Pet {
      id: PetId("p1"), name: "Mimi", mood: Mood.Hungry("hay"), plain: Plain { value: 1 }
    })
  }
`)(read);
export const all = iso(`
  field Root.all(id: PetId, pet: Pet, mood: Mood, voice: Voice, plain: Plain)
`)(read);
iso(`fn(name: String) => Page(name)`);
