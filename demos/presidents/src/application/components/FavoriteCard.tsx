import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import type { SelectProps } from '../component';
import { EmptyFrame, PendingFrame } from './Frame';

export const FavoriteCard = iso(`
  field TermRef.FavoriteCard @description(
    "The card appears as soon as its term is there."
  ) => Cell* Async* Result* {
    fetch {
      Card
    }
  }
`)(({ data }) => {
  return function FavoriteCardComponent({ onSelect }: SelectProps) {
    const term = useCell(data);
    if (term.kind === 'Async.Pending') {
      return <PendingFrame>Loading…</PendingFrame>;
    }
    if (term.value.kind === 'Result.Err') {
      return <EmptyFrame>The term did not load.</EmptyFrame>;
    }
    const { Card } = term.value.value.fetch;
    return <Card onSelect={onSelect} />;
  };
});
