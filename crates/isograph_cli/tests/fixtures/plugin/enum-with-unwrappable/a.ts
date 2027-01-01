iso(`enum Access<T> @unwrappable { Denied(String), Granted(T) }`);
iso(`struct Pet { name: String, chart: Access<String> }`);
export const pet = iso(`field Root.pet to Pet`)(read);
