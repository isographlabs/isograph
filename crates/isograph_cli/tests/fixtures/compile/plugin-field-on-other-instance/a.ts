iso(`struct Pet { name: String }`);
export const pets = iso(`field Root.pets to Edge<Pet>`)(read);
export const names = iso(`field Root.names to Edge<String>`)(read);
export const label = iso(`field Edge<Pet>.label`)(read);
