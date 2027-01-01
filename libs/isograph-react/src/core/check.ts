import { getParentRecordKey } from './cache';
import type { NormalizationAstNodes } from './entrypoint';
import type { Variables } from './FragmentReference';
import type {
  DataTypeValueLinked,
  IsographEnvironment,
  StoreLink,
  StoreRecord,
} from './IsographEnvironment';
import { logMessage } from './logging';
import { getStoreRecordProxy } from './optimisticProxy';
import { isArray } from './util';

export type ShouldFetch = RequiredShouldFetch | 'IfNecessary';
export type RequiredShouldFetch = 'Yes' | 'No';

export const DEFAULT_SHOULD_FETCH_VALUE: ShouldFetch = 'IfNecessary';

type FetchOptionsShared<TReadOutData> = {
  onComplete?: (data: TReadOutData) => void;
  onError?: () => void;
};

export interface FetchOptions<TReadOutData, TRawResponseType>
  extends FetchOptionsShared<TReadOutData> {
  shouldFetch?: ShouldFetch;
  optimisticNetworkResponse?: TRawResponseType;
}

export interface RequiredFetchOptions<TReadOutData>
  extends FetchOptionsShared<TReadOutData> {
  shouldFetch: RequiredShouldFetch;
}

export type CheckResult =
  | {
      kind: 'EnoughData';
    }
  | {
      kind: 'MissingData';
      record: StoreLink;
    };

export function check(
  environment: IsographEnvironment,
  normalizationAst: NormalizationAstNodes,
  variables: Variables,
  root: StoreLink,
): CheckResult {
  const newStoreRecord = getStoreRecordProxy(environment.store, root);

  if (newStoreRecord == null) {
    return {
      kind: 'MissingData',
      record: root,
    };
  }

  const checkResult = checkFromRecord(
    environment,
    normalizationAst,
    variables,
    newStoreRecord,
    root,
  );
  logMessage(environment, () => ({
    kind: 'EnvironmentCheck',
    result: checkResult,
  }));
  return checkResult;
}

function checkFromLinkedValue(
  environment: IsographEnvironment,
  normalizationAst: NormalizationAstNodes,
  variables: Variables,
  linkedValue: DataTypeValueLinked,
  parentRecordLink: StoreLink,
): CheckResult {
  if (linkedValue === undefined) {
    return {
      kind: 'MissingData',
      record: parentRecordLink,
    };
  } else if (linkedValue == null) {
    return { kind: 'EnoughData' };
  }

  if (isArray(linkedValue)) {
    for (const item of linkedValue) {
      const result = checkFromLinkedValue(
        environment,
        normalizationAst,
        variables,
        item,
        parentRecordLink,
      );

      if (result.kind === 'MissingData') {
        return result;
      }
    }
    return { kind: 'EnoughData' };
  }

  const linkedRecord = getStoreRecordProxy(environment.store, linkedValue);

  if (linkedRecord === undefined) {
    return {
      kind: 'MissingData',
      record: linkedValue,
    };
  } else if (linkedRecord == null) {
    return { kind: 'EnoughData' };
  }

  // TODO in __DEV__ assert linkedRecord is an object
  return checkFromRecord(
    environment,
    normalizationAst,
    variables,
    linkedRecord,
    linkedValue,
  );
}

function checkFromRecord(
  environment: IsographEnvironment,
  normalizationAst: NormalizationAstNodes,
  variables: Variables,
  record: StoreRecord,
  recordLink: StoreLink,
): CheckResult {
  normalizationAstLoop: for (const normalizationAstNode of normalizationAst) {
    switch (normalizationAstNode.kind) {
      case 'Scalar': {
        const parentRecordKey = getParentRecordKey(
          normalizationAstNode,
          variables,
        );
        const scalarValue = record[parentRecordKey];

        // null means the value is known to be missing, so it must
        // be exactly undefined
        if (scalarValue === undefined) {
          return {
            kind: 'MissingData',
            record: recordLink,
          };
        }
        continue normalizationAstLoop;
      }
      case 'Linked': {
        const parentRecordKey = getParentRecordKey(
          normalizationAstNode,
          variables,
        );

        const result = checkFromLinkedValue(
          environment,
          normalizationAstNode.selections,
          variables,
          record[parentRecordKey],
          recordLink,
        );

        if (result.kind === 'MissingData') {
          return result;
        }

        continue normalizationAstLoop;
      }
      case 'InlineFragment': {
        const existingRecordTypename = record['__typename'];

        if (existingRecordTypename == null) {
          return {
            kind: 'MissingData',
            record: recordLink,
          };
        }

        if (existingRecordTypename === normalizationAstNode.type) {
          const result = checkFromRecord(
            environment,
            normalizationAstNode.selections,
            variables,
            record,
            recordLink,
          );

          if (result.kind === 'MissingData') {
            return result;
          }
        }

        continue normalizationAstLoop;
      }
    }
  }

  return {
    kind: 'EnoughData',
  };
}
