// If an argument and a global have the same name, the function receives the
// global.
iso(`fn(id: String, size: Number @global) => { pet(id) { sound }, sized(size) }`);
