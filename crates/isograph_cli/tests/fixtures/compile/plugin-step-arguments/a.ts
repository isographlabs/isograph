// step { "function": "written", "index": 0, "arguments": { "b": { "Text": "Mimi" }, "a": { "Text": "Kiki" } } }
// step { "function": "copied", "plan": 1, "index": 0, "arguments": { "id": { "Variable": 0 } } }
// step { "function": "copiedGlobal", "index": 0, "arguments": { "ofPage": { "Global": "size" } } }
// step { "function": "needsGlobals", "index": 0, "globals": ["store", "cache"] }
// step { "function": "both", "index": 0, "arguments": { "store": { "Text": "x" } }, "globals": ["store"] }
// step { "function": "disposable", "disposable": true, "index": 1 }

iso(`struct Pet { name: String }`);
export const pet = iso(`field Root.pet(id: String) to Pet`)(read);
export const sound = iso(`field Pet.sound`)(read);
export const clock = iso(`field Root.clock`)(read);
export const sized = iso(`field Root.sized(size: Number)`)(read);
