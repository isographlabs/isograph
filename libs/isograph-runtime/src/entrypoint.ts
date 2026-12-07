import type { EntityName, NormalizationAst } from './normalizationAst';
import type { ReaderArtifact, ResolverParam } from './readerAst';

/** The default export of an `entrypoint.ts` artifact: an entrypoint whose field's param type
 * is `TParam` and output type is `TOutput`, on the root entity `TEntityName`. */
export type IsographEntrypoint<
  TParam extends ResolverParam<TEntityName>,
  TOutput,
  TEntityName extends EntityName,
> = {
  readonly kind: 'Entrypoint';
  /** `<Entity>.<selectable>`. */
  readonly name: string;
  readonly queryText: string;
  readonly normalizationAst: NormalizationAst<TEntityName>;
  /** Returns the field's reader artifact. A function, so that loading this module does not
   * read the reader artifact's module, which imports the field's source file. */
  readonly readerArtifact: () => ReaderArtifact<TParam, TOutput, TEntityName>;
};
