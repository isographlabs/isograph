// file ofTheProject
// file lists/all
// file ofClock for fn() => clock
// file ofNoEntrypoint for fn() => Page
// file shared
// file shared for fn() => clock
// file shared for Root.clock

iso(`struct Pet { name: String }`);
export const pet = iso(`field Root.pet(id: String) to Pet`)(read);
export const sound = iso(`field Pet.sound`)(read);
export const clock = iso(`field Root.clock`)(read);
