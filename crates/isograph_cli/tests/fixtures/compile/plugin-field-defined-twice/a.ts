// listed Root.listedTwice
iso(`struct Pet { name: String, color: String, food: String }`);
export const pet = iso(`field Root.pet to Pet`)(read);
export const toy = iso(`field Root.toy`)(read);
export const ownerName = iso(`field Owner.name`)(read);
export const onEvery = iso(`field Pet.onEvery`)(read);
export const onString = iso(`field<T> T.onString`)(read);
export const size = iso(`field<T> Array<T>.size`)(read);
export const food = iso(`field Pet.food`)(read);
export const sound = iso(`field Pet.sound`)(read);
export const listedTwice = iso(`field Root.listedTwice`)(read);
export const line = iso(`field Root.line`)(read);
