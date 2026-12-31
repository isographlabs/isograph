// listed Root.toy
iso(`struct Pet { name: String }`);
export const pet = iso(`field Root.pet to Pet`)(read);
