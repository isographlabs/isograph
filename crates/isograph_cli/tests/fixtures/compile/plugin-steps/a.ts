// step { "function": "last" }
// step { "function": "beyondTheLast", "index": 99 }
// step { "function": "first", "index": 0 }
// step { "function": "firstToo", "index": 0 }
// step { "function": "beforePet", "index": 1 }
// step { "function": "firstOfThePet", "plan": 1, "index": 0 }
// step { "function": "lastOfThePet", "plan": 1 }
// step { "function": "inNoPlan", "plan": 2 }

iso(`struct Pet { name: String }`);
export const pet = iso(`field Root.pet(id: String) to Pet`)(read);
export const sound = iso(`field Pet.sound`)(read);
export const clock = iso(`field Root.clock`)(read);
