import type { luckyNumber as resolver } from '../../../../data-layer/fields.ts';

declare const typed: (<T>() => ReturnType<typeof resolver>) & typeof resolver;
export type every_type__luckyNumber__output_type<T> = ReturnType<
  typeof typed<T>
>;
