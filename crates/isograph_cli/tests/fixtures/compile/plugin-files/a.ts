// file ofPet for Pet
// file types/ofVoice for Voice
// file ofPetField for Root.pet
// file shared for Root.pet
// file shared for Pet
// file ofSound for Pet.sound
// file ofFood for Pet.food
iso(`struct Pet { name: String }`);
export const Voice = iso(`entity Voice`)<string>();
export const pet = iso(`field Root.pet to Pet`)(read);
export const sound = iso(`field Pet.sound to Voice`)(read);
export const food = iso(`field Pet.food`)(read);
