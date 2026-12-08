import type { EntityName } from './normalizationAst';

export type RecordId = string;

/** Points at record `id` of the entity `TEntityName`. */
export type Link<TEntityName extends EntityName> = {
  readonly entityName: TEntityName;
  readonly id: RecordId;
};

export type JsonValue =
  | null
  | boolean
  | number
  | string
  | ReadonlyArray<JsonValue>
  | JsonObject;
export type JsonObject = { readonly [key: string]: JsonValue };

/** Operation variables by name. Every variable of the operation is present (Variables). */
export type Variables = { readonly [name: string]: JsonValue };
