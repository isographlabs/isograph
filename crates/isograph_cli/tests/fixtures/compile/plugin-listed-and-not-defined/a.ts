// listed Toy
iso(`struct Pet { name: String }`);
export const pet = iso(`field Root.pet to Pet`)(read);
