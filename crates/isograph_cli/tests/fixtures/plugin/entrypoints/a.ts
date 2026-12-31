iso(`struct PetId(String)`);
iso(`struct Pet { id: PetId @id, name: String }`);
iso(`enum Mood { Happy, Hungry(String) }`);
export const pet = iso(`field Root.pet(id: PetId) to Pet`)(read);
export const friends = iso(`field Pet.friends(count: Number) to Pet`)(read);
export const feel = iso(`field Root.feel(mood: Mood)`)(read);
export const echo = iso(`field Root.echo<T>(value: T)`)(read);
