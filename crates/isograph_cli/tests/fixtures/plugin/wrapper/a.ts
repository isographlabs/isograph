iso(`struct PetId(String)`);
iso(`struct Names(Array<String>)`);
iso(`struct Filter { name: String }`);
iso(`struct Search(Filter)`);
iso(`struct Pet { id: PetId, name: String }`);
export const pet = iso(`field Root.pet(id: PetId) to Pet`)(read);
export const names = iso(`field Root.names(names: Names)`)(read);
export const find = iso(`field Root.find(search: Search)`)(read);
export const text = iso(`field PetId.text`)(read);
