iso(`struct Pet { id: PetId @id, name: String, owner: Owner, mood: Mood }`);
iso(`struct PetId(String)`);
iso(`enum Mood { Happy, With(Owner) }`);
export const pet = iso(`field Root.pet to Pet`)(read);
export const pets = iso(`field Owner.pets to Array<Pet>`)(read);
export const log = iso(`field<T> T.log`)(read);
