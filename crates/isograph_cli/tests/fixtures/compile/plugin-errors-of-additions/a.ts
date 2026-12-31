// error fn() => Page: The plugin does not support Page.
// error without location fn() => clock: The plugin does not support clock.
// error fn() => Wrong: The plugin does not support Wrong.
// error additions: The plugin cannot write the list.

iso(`struct Pet { name: String }`);
export const pet = iso(`field Root.pet(id: String) to Pet`)(read);
export const sound = iso(`field Pet.sound`)(read);
export const clock = iso(`field Root.clock`)(read);
