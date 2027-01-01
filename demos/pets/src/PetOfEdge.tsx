import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const PetOfEdge = iso(`
  field PetEdge.PetOfEdge {
    node {
      PetCard
    }
  }
`)(({ data }) => {
  return function PetOfEdgeComponent() {
    const { PetCard } = readPromise(useCell(data).node);
    return <PetCard />;
  };
});
