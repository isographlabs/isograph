import type { bring as resolver } from '../../../../plugins/test/functions/bring_f4a95dd63af8dfa1';

declare const typed: (<U>() => ReturnType<typeof resolver>) & typeof resolver;
export type SillyPet__bring__output_type<U> = ReturnType<typeof typed<U>>;
