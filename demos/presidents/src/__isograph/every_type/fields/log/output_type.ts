import type { log as resolver } from '../../../plugins/test/0ec497607250a342/log';

declare const typed: (<T>() => ReturnType<typeof resolver>) & typeof resolver;
export type every_type__log__output_type<T> = ReturnType<typeof typed<T>>[0];
