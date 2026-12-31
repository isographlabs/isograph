export const Cache = iso(`entity Cache`)<Map<string, unknown>>();
iso(`struct Pet { name: String }`);
export const pet = iso(`
  field Root.pet(id: String, cache: Cache @global, size: Number @global) to Pet
`)(read);
export const sound = iso(`field Pet.sound(cache: Cache @global, volume: Number)`)(read);
export const clock = iso(`field Root.clock(now: Number @global)`)(read);
