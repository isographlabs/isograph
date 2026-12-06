import type { Edge } from './src/graph/edges';
import type {
  MutableDerivedNode,
  MutableRetain,
  MutableSourceNode,
} from './src/graph/nodes';

/**
 * Every string-named field of a node, an edge or a retain, except `value`.
 * Brands are symbols and never exist at runtime.
 */
type InternalField = Exclude<
  | keyof MutableDerivedNode<unknown>
  | keyof MutableSourceNode<unknown>
  | keyof Edge<unknown>
  | keyof MutableRetain<unknown>,
  symbol | 'value'
>;

/**
 * Short names for the fields of internal objects (nodes, edges and retains).
 * Each is an abbreviation of the field it replaces: the initials of its
 * camelCase words, or two letters of a one-word name, with a letter added
 * where two fields would share initials (`dy` and `dt` for dependency and
 * dependent).
 * A consumer's minifier renames variables but keeps property names, so the
 * default build renames these fields in the emitted JavaScript. `value` stays,
 * because `SourceNode` exposes it. The names are fixed here so that the ESM and
 * CommonJS builds agree, and so that the tests of the default build can apply
 * the same renaming to their own reads of these fields. The type requires an
 * entry for every field and no other, and the build checks the map (see
 * tsdown.config.ts).
 */
export const internalFieldNames = {
  callbackState: 'cs',
  computation: 'cp',
  dependency: 'dy',
  dependent: 'dt',
  dependentsStatus: 'ds',
  firstDependent: 'fd',
  firstDerivedDependency: 'fdd',
  firstKnownMarkedDependentEdge: 'fkm',
  firstRetain: 'fr',
  firstSourceDependency: 'fsd',
  lastDerivedDependency: 'ldd',
  lastSourceDependency: 'lsd',
  nextDependencyEdge: 'ndy',
  nextDependentEdge: 'ndt',
  nextRetain: 'nr',
  node: 'nd',
  onChange: 'oc',
  previousDependentEdge: 'pdt',
  previousRetain: 'pr',
  status: 'st',
  traversalFlags: 'tf',
} as const satisfies Record<InternalField, string>;

/** Matches exactly the field names that `internalFieldNames` renames. */
export const internalFieldPattern = new RegExp(
  `^(${Object.keys(internalFieldNames).join('|')})$`,
);
