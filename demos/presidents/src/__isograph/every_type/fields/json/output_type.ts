import type { json as resolver } from '@isograph/json';

declare const typed: (<T>() => ReturnType<typeof resolver>) & typeof resolver;
export type every_type__json__output_type<T> = ReturnType<typeof typed<T>>;
