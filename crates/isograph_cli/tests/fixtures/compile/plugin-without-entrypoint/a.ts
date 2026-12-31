// file ofTheProject
// step { "function": "inNoPlan" }

iso(`struct Pet { name: String }`);
export const pet = iso(`field Root.pet(id: String) to Pet`)(read);
export const sound = iso(`field Pet.sound`)(read);
export const clock = iso(`field Root.clock`)(read);
