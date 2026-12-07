/**
 * The pet demo's runtime module. It re-exports `@isograph/runtime` and replaces each
 * function that takes a `RuntimeConfig` with one that closes over this project's config.
 * Hand-written for now; the compiler will generate it.
 */
import * as runtime from '@isograph/runtime';
import type {
  EntityName,
  ExtractParameters,
  FetchOptions,
  IsographEntrypoint,
  IsographEnvironment,
  JsonObject,
  NormalizationAst,
  ResolverParam,
  RuntimeConfig,
  Store,
  Variables,
} from '@isograph/runtime';

export * from '@isograph/runtime';

export const config: RuntimeConfig = {
  discriminatorResponseKey: '__typename',
};

export function normalize(
  store: Store,
  ast: NormalizationAst,
  response: JsonObject,
  variables: Variables,
): void {
  runtime.normalize(config, store, ast, response, variables);
}

export function fetchEntrypoint<
  TParam extends ResolverParam<TEntityName>,
  TOutput,
  TEntityName extends EntityName,
>(
  environment: IsographEnvironment,
  entrypoint: IsographEntrypoint<TParam, TOutput, TEntityName>,
  variables: ExtractParameters<TParam>,
  fetchOptions: FetchOptions<TOutput> | null,
): ReturnType<typeof runtime.fetchEntrypoint> {
  return runtime.fetchEntrypoint(
    config,
    environment,
    entrypoint,
    variables,
    fetchOptions,
  );
}

export function getOrCreateCacheForArtifact<
  TParam extends ResolverParam<TEntityName>,
  TOutput,
  TEntityName extends EntityName,
>(
  environment: IsographEnvironment,
  entrypoint: IsographEntrypoint<TParam, TOutput, TEntityName>,
  variables: ExtractParameters<TParam>,
  fetchOptions: FetchOptions<TOutput> | null,
): ReturnType<typeof runtime.getOrCreateCacheForArtifact> {
  return runtime.getOrCreateCacheForArtifact(
    config,
    environment,
    entrypoint,
    variables,
    fetchOptions,
  );
}
