declare const sourceBrand: unique symbol;
declare const derivedBrand: unique symbol;
declare const retainBrand: unique symbol;

/** A value that `writeSource` replaces. */
export type SourceNode<TValue> = { readonly [sourceBrand]: TValue };

/** A value that Pico computes from other nodes. */
export type DerivedNode<TValue> = { readonly [derivedBrand]: TValue };

export type GraphNode<TValue> = SourceNode<TValue> | DerivedNode<TValue>;

/** Keeps a node computed until `releaseRetain`. */
export type Retain<TValue> = { readonly [retainBrand]: TValue };

/** The types of the values of a list of nodes, in the same order. */
export type ValuesOf<TReads extends ReadonlyArray<GraphNode<unknown>>> = {
  readonly [K in keyof TReads]: TReads[K] extends GraphNode<infer TValue>
    ? TValue
    : never;
};
