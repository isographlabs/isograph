export const Voice = iso(`entity Voice`)<(text: string) => string>();
export const Box = iso(`entity Box<T>`)<<T>() => Array<T>>();
export const voice = iso(`field Root.voice to Voice`)(read);
export const hear = iso(`field Root.hear(voice: Voice)`)(read);
export const boxed = iso(`field Root.boxed to Box<String>`)(read);
export const play = iso(`field Voice.play`)(read);
export const get = iso(`field<T> Box<T>.get`)(read);
