iso(`struct Pet { name: String }`);
iso(`struct Edge<T> { node: T }`);
export const pet = iso(`field Root.pet to Option<Pet>`)(read);
export const pets = iso(`field Root.pets to Array<Pet>`)(read);
export const edge = iso(`field Root.edge to Edge<Pet>`)(read);
export const onOption = iso(`field Option<Pet>.onOption`)(read);
export const onArray = iso(`field Array<Pet>.onArray`)(read);
export const onEdge = iso(`field Edge<Pet>.onEdge`)(read);
