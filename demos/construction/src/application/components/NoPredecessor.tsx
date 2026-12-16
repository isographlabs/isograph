// Plain React components for a predecessor or a successor that the endpoint
// answered null for.

/** Why the president with that number has no predecessor in the collection. */
export function NoPredecessor({ number }: { readonly number: number }) {
  return number === 1 ? (
    <>Nobody. Somebody had to go first.</>
  ) : (
    <NotInCollection />
  );
}

export function NotInCollection() {
  return <>Not in this collection. Frames are expensive.</>;
}
