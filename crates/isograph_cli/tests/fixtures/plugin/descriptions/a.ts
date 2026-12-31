iso(`struct PetId(String) @description("An ID, such as \"p1\".")`);
iso(`
  struct Pet @description("A pet of the *hotel*.") {
    id: PetId @id @description("The server gives it.")
    name: String @description("The pet answers to it.\n\n- a *list*")
    mood: Mood
    plain: Plain
  }
`);
iso(`
  enum Mood @description("How the pet feels.") {
    Happy @description("The pet has all that it needs.")
    Hungry(String) @description("The payload is the food.")
  }
`);
export const Voice = iso(`
  entity Voice @description("What the pet says.")
`)<string>();
iso(`struct Plain { value: Number }`);
export const pet = iso(`
  field Root.pet(
    name: String @description("The name on the collar.")
    age: Number @description("In years.")
    clock: Number @global @description("The time in milliseconds.")
  ) to Pet @description("Finds a pet.")
`)(read);
export const voice = iso(`field Root.voice to Voice @description("Records it.")`)(read);
export const show = iso(`
  field Root.show(mood: Mood @description("Its mood."), id: PetId, pet: Pet)
`)(read);
export const log = iso(`field<T> T.log @description("Writes the value.")`)(read);
