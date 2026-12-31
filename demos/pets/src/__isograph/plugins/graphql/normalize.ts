import {
  type ArgumentName,
  type ArgumentValues,
  type DataId,
  type EncounteredIds,
  type FieldName,
  getOrInsertRecord,
  getParentRecordKey,
  getStoreKeyChunkForArgument,
  type GraphQLStore,
  ROOT_ID,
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
  readonly id?: DataId | null;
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

function getDataIdOfNetworkResponse(
  queryType: TypeName,
  parentRecordLink: StoreLink,
  dataToNormalize: NetworkResponseObject,
  astNode: NormalizationLinkedField,
  variables: Variables,
  indexes: ReadonlyArray<number>,
): DataId {
  if (astNode.concreteType === queryType) {
    return ROOT_ID;
  }
  const dataId = dataToNormalize.id;
  if (dataId != null) {
    return dataId;
  }
  const { __typename, __link } = parentRecordLink;
  const args = getArgumentValues(astNode.arguments, variables);
  return [
    [`${__typename}:${__link}`, astNode.fieldName, ...indexes].join('.'),
    ...args.map(getStoreKeyChunkForArgument),
  ].join('') as DataId;
}

export function normalizeDataIntoRecord(
  mutableStore: GraphQLStore,
  queryType: TypeName,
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
          queryType,
          normalizationNode,
          networkResponseParentRecord,
          mutableTargetParentRecord,
          targetParentRecordLink,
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
  queryType: TypeName,
  astNode: NormalizationLinkedField,
  networkResponseParentRecord: NetworkResponseObject,
  mutableTargetParentRecord: StoreRecord,
  targetParentRecordLink: StoreLink,
  variables: Variables,
  mutableEncounteredIds: EncounteredIds,
): void {
  const parentRecordKey = getParentRecordKey(
    astNode.fieldName,
    getArgumentValues(astNode.arguments, variables),
  );
  mutableTargetParentRecord[parentRecordKey] = normalizeLinks(
    mutableStore,
    queryType,
    astNode,
    networkResponseParentRecord[getNetworkResponseKey(astNode)],
    targetParentRecordLink,
    variables,
    [],
    mutableEncounteredIds,
  );
}

function normalizeLinks(
  mutableStore: GraphQLStore,
  queryType: TypeName,
  astNode: NormalizationLinkedField,
  networkResponseData: unknown,
  targetParentRecordLink: StoreLink,
  variables: Variables,
  indexes: ReadonlyArray<number>,
  mutableEncounteredIds: EncounteredIds,
): unknown {
  if (networkResponseData == null) {
    return null;
  }
  if (indexes.length < astNode.listDepth) {
    return (networkResponseData as ReadonlyArray<unknown>).map((item, index) =>
      normalizeLinks(
        mutableStore,
        queryType,
        astNode,
        item,
        targetParentRecordLink,
        variables,
        [...indexes, index],
        mutableEncounteredIds,
      ),
    );
  }
  const dataId = normalizeNetworkResponseObject(
    mutableStore,
    queryType,
    astNode,
    networkResponseData as NetworkResponseObject,
    targetParentRecordLink,
    variables,
    indexes,
    mutableEncounteredIds,
  );
  return { __link: dataId, __typename: astNode.concreteType };
}

function normalizeNetworkResponseObject(
  mutableStore: GraphQLStore,
  queryType: TypeName,
  astNode: NormalizationLinkedField,
  networkResponseData: NetworkResponseObject,
  targetParentRecordLink: StoreLink,
  variables: Variables,
  indexes: ReadonlyArray<number>,
  mutableEncounteredIds: EncounteredIds,
): DataId {
  const dataId = getDataIdOfNetworkResponse(
    queryType,
    targetParentRecordLink,
    networkResponseData,
    astNode,
    variables,
    indexes,
  );
  const link = { __link: dataId, __typename: astNode.concreteType };
  normalizeDataIntoRecord(
    mutableStore,
    queryType,
    astNode.selections,
    networkResponseData,
    getOrInsertRecord(mutableStore, link),
    link,
    variables,
    mutableEncounteredIds,
  );
  return dataId;
}
