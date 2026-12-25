import { useCell } from '@isograph/react';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';
import { NoPredecessor } from './NoPredecessor';

// TypeScript infers a field's type from its function, and `data` here holds
// this same field on another record. The annotation of the return type
// breaks that circle.
export const Lineage = iso(`
  field Term.Lineage @description(
    "Each card loads its predecessor, one at a time, back to Washington."
  ) {
    Card
    predecessor {
      when Some {
        Lineage
      }
    }
  }
`)(({ data, self }): Component<SelectProps> => {
  log('constructing', `Term(${self.number}).Lineage`);
  return function LineageComponent({ onSelect }) {
    const selected = useCell(data);
    return (
      <>
        <li className="lineage-link">
          <selected.Card onSelect={onSelect} />
        </li>
        <Suspense fallback={<li className="lineage-pending">Loading…</li>}>
          <ReadPromiseWrapper wrapper={selected.predecessor}>
            {({ Some: predecessor }) =>
              predecessor == null ? (
                <li className="lineage-end">
                  <NoPredecessor />
                </li>
              ) : (
                <predecessor.Lineage onSelect={onSelect} />
              )
            }
          </ReadPromiseWrapper>
        </Suspense>
      </>
    );
  };
});
