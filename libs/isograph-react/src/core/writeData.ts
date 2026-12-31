import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  type EncounteredIds,
  type NetworkResponseObject,
  normalizeData,
} from './cache';
import type { IsographEntrypoint, NormalizationAst } from './entrypoint';
import type {
  ExtractParameters,
  FragmentReference,
  UnknownTReadFromStore,
} from './FragmentReference';
import {
  type IsographEnvironment,
  ROOT_ID,
  getOrLoadReaderWithRefetchQueries,
  type TypeName,
} from './IsographEnvironment';
import { logMessage } from './logging';
import { retainQueryWithoutMakingNetworkRequest } from './makeNetworkRequest';
import { addNetworkResponseStoreLayer } from './optimisticProxy';
import { callSubscriptions } from './subscribe';

export function writeData<
  TReadFromStore extends UnknownTReadFromStore,
  TRawResponseType extends NetworkResponseObject,
  TClientFieldValue,
>(
  environment: IsographEnvironment,
  entrypoint: IsographEntrypoint<
    TReadFromStore,
    TClientFieldValue,
    NormalizationAst,
    TRawResponseType
  >,
  data: TRawResponseType,
  variables: ExtractParameters<TReadFromStore>,
): ItemCleanupPair<FragmentReference<TReadFromStore, TClientFieldValue>> {
  const encounteredIds: EncounteredIds = new Map();
  environment.store = addNetworkResponseStoreLayer(environment.store);
  normalizeData(
    environment,
    environment.store,
    entrypoint.networkRequestInfo.normalizationAst.selections,
    data,
    variables,
    { __link: ROOT_ID, __typename: entrypoint.concreteType as TypeName },
    encounteredIds,
  );
  logMessage(environment, () => ({
    kind: 'AfterNormalization',
    store: environment.store,
    encounteredIds,
  }));

  callSubscriptions(environment, encounteredIds);

  const { fieldName, readerArtifactKind, readerWithRefetchQueries } =
    getOrLoadReaderWithRefetchQueries(
      environment,
      entrypoint.readerWithRefetchQueries,
    );
  const [networkRequest, disposeNetworkRequest] =
    retainQueryWithoutMakingNetworkRequest(environment, entrypoint, variables);

  return [
    {
      kind: 'FragmentReference',
      readerWithRefetchQueries,
      fieldName,
      readerArtifactKind,
      root: {
        __link: ROOT_ID,
        __typename: entrypoint.concreteType as TypeName,
      },
      variables,
      networkRequest,
    },
    () => {
      disposeNetworkRequest();
    },
  ];
}
