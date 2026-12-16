// Plain React components for a predecessor or a successor that the endpoint
// answered null for.

export function NoPredecessor() {
  return <>Nobody. Somebody had to go first.</>;
}

export function NotInCollection() {
  return (
    <>The paintings run out here. The curator does not hold with photographs.</>
  );
}
