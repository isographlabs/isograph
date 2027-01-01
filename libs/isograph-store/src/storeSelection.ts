import type {
  LinkedParentRecordKey,
  ParentRecordKey,
  ScalarParentRecordKey,
  TypeName,
} from './recordStore';

declare const listDepthBrand: unique symbol;
export type ListDepth = number & { readonly [listDepthBrand]: true };

export type StoreSelections = ReadonlyArray<StoreSelection>;

export type StoreSelection =
  | {
      readonly kind: 'StoreSelection.Scalar';
      readonly key: ScalarParentRecordKey;
      readonly listDepth: ListDepth;
    }
  | {
      readonly kind: 'StoreSelection.Linked';
      readonly key: LinkedParentRecordKey;
      readonly listDepth: ListDepth;
      readonly selections: StoreSelections;
    }
  | {
      readonly kind: 'StoreSelection.InlineFragment';
      readonly type: TypeName;
      readonly selections: StoreSelections;
    };

export type StoreField = Exclude<
  StoreSelection,
  { kind: 'StoreSelection.InlineFragment' }
>;

export function activeStoreFields(
  selections: StoreSelections,
  type: TypeName | undefined,
  mutableFields = new Map<ParentRecordKey, StoreField>(),
): ReadonlyMap<ParentRecordKey, StoreField> {
  for (const field of selections) {
    if (field.kind === 'StoreSelection.InlineFragment') {
      if (field.type === type)
        activeStoreFields(field.selections, type, mutableFields);
    } else {
      const previous = mutableFields.get(field.key);
      if (
        field.kind === 'StoreSelection.Linked' &&
        previous?.kind === 'StoreSelection.Linked'
      ) {
        mutableFields.set(field.key, {
          ...field,
          selections: [...previous.selections, ...field.selections],
        });
      } else {
        mutableFields.set(field.key, field);
      }
    }
  }
  return mutableFields;
}
