// unlisted Mood
// unlisted Root.pet
// unlisted Pet.sound
iso(`struct Pet { name: String, mood: Mood }`);
iso(`enum Mood { Happy, Hungry(String) }`);
export const pet = iso(`field Root.pet to Pet`)(read);
export const sound = iso(`field Pet.sound`)(read);
