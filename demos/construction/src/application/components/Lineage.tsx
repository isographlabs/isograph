import { readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';
import { NoPredecessor } from './NoPredecessor';

// A component that selects itself. It renders one president's card, then the
// Lineage of that president's predecessor, which renders the Lineage of its
// own predecessor. Each predecessor is a request, sent when the president
// after it has arrived. The line ends where the endpoint answers null.
//
// TypeScript infers a field's type from its function, and `data` here holds
// this same field on another record. The annotation of the return type
// breaks that circle.
export const Lineage = iso(`
  field President.Lineage {
    Card
    number
    predecessor {
      Lineage
    }
  }
`)(({ data }): Component<SelectProps> => {
  log('creating', 'President.Lineage');
  function Predecessor({ onSelect }: SelectProps) {
    const predecessor = readPromise(data.predecessor);
    return predecessor == null ? (
      <li className="lineage-end">
        <NoPredecessor number={data.number} />
      </li>
    ) : (
      <predecessor.Lineage onSelect={onSelect} />
    );
  }
  return function LineageComponent({ onSelect }) {
    return (
      <>
        <li className="lineage-link">
          <data.Card onSelect={onSelect} />
        </li>
        <Suspense
          fallback={
            <li className="lineage-pending">Sending for the one before…</li>
          }
        >
          <Predecessor onSelect={onSelect} />
        </Suspense>
      </>
    );
  };
});
