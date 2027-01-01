import type { log as resolver } from '../../../plugins/test/functions/log_6a13bf395934c728';

declare const typed: (<T>() => ReturnType<typeof resolver>) & typeof resolver;
export type every_type__log__output_type<T> = ReturnType<typeof typed<T>>[0];
