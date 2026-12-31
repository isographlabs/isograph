iso(`struct Pet { name: String, age: Number, owner: Owner, unread: Boolean }`);
iso(`struct Owner { name: String }`);
iso(`struct Empty {}`);
export const pet = iso(`field Root.pet to Pet`)(read);
