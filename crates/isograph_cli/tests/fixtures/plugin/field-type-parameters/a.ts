iso(`struct Pet { name: String }`);
iso(`struct Pair<A, B> { left: A, right: B }`);
iso(`struct Edge<T> { node: T }`);
export const pet = iso(`field Root.pet to Pet`)(read);
export const edge = iso(`field Root.edge to Edge<Pet>`)(read);
export const get = iso(`field<T> T.get<U>(key: U)`)(read);
export const pair = iso(`field<T> T.pair<U>(other: U) to Pair<T, U>`)(read);
export const both = iso(`field Pet.both<A, B>(a: A, b: B)`)(read);
export const withOther = iso(`field<T> Edge<T>.with<U>(other: U) to Pair<T, U>`)(read);
