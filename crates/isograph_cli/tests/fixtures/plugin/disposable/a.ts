iso(`struct Pet { name: String }`);
export const timer = iso(`field Root.timer @disposable`)(read);
export const pet = iso(`field Root.pet to Pet @disposable`)(read);
export const pets = iso(`field Root.pets to Array<Pet> @disposable`)(read);
export const sound = iso(`field Pet.sound @disposable @description("Plays it.")`)(read);
export const log = iso(`field<T> T.log @disposable`)(read);
