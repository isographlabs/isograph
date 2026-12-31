iso(`struct Owner { name: String, favorite: Option<PetId> }`);
export const greet = iso(`field Owner.greet(mood: Mood)`)(read);
export const sound = iso(`field Pet.sound`)(read);
export const text = iso(`field Mood.text`)(read);
export const copy = iso(`field<T> T.copy to T`)(read);
