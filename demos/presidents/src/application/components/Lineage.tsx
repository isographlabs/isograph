import { readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';
import { NoPredecessor } from './NoPredecessor';

// TypeScript infers a field's type from its function, and `data` here holds
// this same field on another record. The annotation of the return type
// breaks that circle.
export const Lineage = iso(`
  field President.Lineage {
    Card
    predecessor {
      Lineage
    }
  }
`)(({ data }): Component<SelectProps> => {
  log('constructing', 'President.Lineage');
  function Predecessor({ onSelect }: SelectProps) {
    const predecessor = readPromise(data.predecessor);
    return predecessor == null ? (
      <li className="lineage-end">
        <NoPredecessor />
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
        <Suspense fallback={<li className="lineage-pending">Loading…</li>}>
          <Predecessor onSelect={onSelect} />
        </Suspense>
      </>
    );
  };
});
