import {
  type ArgumentName,
  type ArgumentValues,
  type DataId,
  type EncounteredIds,
  type FieldName,
  getOrInsertRecord,
  getParentRecordKey,
  type GraphQLStore,
  type StoreLink,
  type StoreRecord,
  type TypeName,
} from './store';

declare const variableNameBrand: unique symbol;
export type VariableName = string & { readonly [variableNameBrand]: true };

declare const networkResponseKeyBrand: unique symbol;
type NetworkResponseKey = string & {
  readonly [networkResponseKeyBrand]: true;
};

export type NetworkResponseObject = {
  readonly id?: DataId;
  readonly [key: NetworkResponseKey]: unknown;
};

type NormalizationAstNode = NormalizationScalarField | NormalizationLinkedField;

export type NormalizationAstNodes = ReadonlyArray<NormalizationAstNode>;

type NormalizationScalarField = {
  readonly kind: 'Scalar';
  readonly fieldName: FieldName;
  readonly arguments: Arguments;
};

type NormalizationLinkedField = {
  readonly kind: 'Linked';
  readonly fieldName: FieldName;
  readonly arguments: Arguments;
  /**
   * How many lists are around the objects in the response: 0 for `Pet`, 1 for
   * `[Pet]` and 2 for `[[Pet]]`. The compiler takes it from the schema, so that
   * we never check at run time whether a value is a list.
   */
  readonly listDepth: number;
  readonly concreteType: TypeName;
  readonly selections: NormalizationAstNodes;
};

type Arguments = ReadonlyArray<
  readonly [name: ArgumentName, variable: VariableName]
>;

export type Variables = { readonly [name: VariableName]: unknown };

const getNetworkResponseKey = ({
  fieldName,
  arguments: args,
}: NormalizationAstNode): NetworkResponseKey =>
  [
    fieldName,
    ...args.map(([name, variable]) => `${name}___v_${variable}`),
  ].join('____') as NetworkResponseKey;

const getArgumentValues = (
  args: Arguments,
  variables: Variables,
): ArgumentValues =>
  args.map(([name, variable]) => [name, variables[variable]]);

export function normalizeDataIntoRecord(
  mutableStore: GraphQLStore,
  normalizationAst: NormalizationAstNodes,
  networkResponseParentRecord: NetworkResponseObject,
  mutableTargetParentRecord: StoreRecord,
  targetParentRecordLink: StoreLink,
  variables: Variables,
  mutableEncounteredIds: EncounteredIds,
): void {
  for (const normalizationNode of normalizationAst) {
    switch (normalizationNode.kind) {
      case 'Scalar':
        normalizeScalarField(
          normalizationNode,
          networkResponseParentRecord,
          mutableTargetParentRecord,
          variables,
        );
        break;
      case 'Linked':
        normalizeLinkedField(
          mutableStore,
          normalizationNode,
          networkResponseParentRecord,
          mutableTargetParentRecord,
          variables,
          mutableEncounteredIds,
        );
        break;
    }
  }
  insertEmptySetIfMissing(
    mutableEncounteredIds,
    targetParentRecordLink.__typename,
  ).add(targetParentRecordLink.__link);
}

function insertEmptySetIfMissing<K, V>(
  mutableMap: Map<K, Set<V>>,
  key: K,
): Set<V> {
  let result = mutableMap.get(key);
  if (result === undefined) {
    result = new Set();
    mutableMap.set(key, result);
  }
  return result;
}

function normalizeScalarField(
  astNode: NormalizationScalarField,
  networkResponseParentRecord: NetworkResponseObject,
  mutableTargetStoreRecord: StoreRecord,
  variables: Variables,
): void {
  const parentRecordKey = getParentRecordKey(
    astNode.fieldName,
    getArgumentValues(astNode.arguments, variables),
  );
  mutableTargetStoreRecord[parentRecordKey] =
    networkResponseParentRecord[getNetworkResponseKey(astNode)] ?? null;
}

function normalizeLinkedField(
  mutableStore: GraphQLStore,
  astNode: NormalizationLinkedField,
  networkResponseParentRecord: NetworkResponseObject,
  mutableTargetParentRecord: StoreRecord,
  variables: Variables,
  mutableEncounteredIds: EncounteredIds,
): void {
  const parentRecordKey = getParentRecordKey(
    astNode.fieldName,
    getArgumentValues(astNode.arguments, variables),
  );
  mutableTargetParentRecord[parentRecordKey] = normalizeLinks(
    mutableStore,
    astNode,
    networkResponseParentRecord[getNetworkResponseKey(astNode)],
    astNode.listDepth,
    variables,
    mutableEncounteredIds,
  );
}

function normalizeLinks(
  mutableStore: GraphQLStore,
  astNode: NormalizationLinkedField,
  networkResponseData: unknown,
  listDepth: number,
  variables: Variables,
  mutableEncounteredIds: EncounteredIds,
): unknown {
  if (networkResponseData == null) {
    return null;
  }
  if (listDepth > 0) {
    return (networkResponseData as ReadonlyArray<unknown>).map((item) =>
      normalizeLinks(
        mutableStore,
        astNode,
        item,
        listDepth - 1,
        variables,
        mutableEncounteredIds,
      ),
    );
  }
  const dataId = normalizeNetworkResponseObject(
    mutableStore,
    astNode,
    networkResponseData as NetworkResponseObject,
    variables,
    mutableEncounteredIds,
  );
  return { __link: dataId, __typename: astNode.concreteType };
}

function normalizeNetworkResponseObject(
  mutableStore: GraphQLStore,
  astNode: NormalizationLinkedField,
  networkResponseData: NetworkResponseObject,
  variables: Variables,
  mutableEncounteredIds: EncounteredIds,
): DataId {
  const dataId = networkResponseData.id!;
  const link = { __link: dataId, __typename: astNode.concreteType };
  normalizeDataIntoRecord(
    mutableStore,
    astNode.selections,
    networkResponseData,
    getOrInsertRecord(mutableStore, link),
    link,
    variables,
    mutableEncounteredIds,
  );
  return dataId;
}
