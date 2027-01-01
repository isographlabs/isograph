import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import type { SelectProps } from '../component';
import { EmptyFrame, PendingFrame } from './Frame';

export const FavoriteCard = iso(`
  field TermRef.FavoriteCard @description(
    "The card appears as soon as its term is there."
  ) => Cell* Result* Async* {
    fetch {
      Card
    }
  }
`)(({ data }) => {
  return function FavoriteCardComponent({ onSelect }: SelectProps) {
    const term = useCell(data);
    if (term.kind === 'Result.Err') {
      return <EmptyFrame>The term did not load.</EmptyFrame>;
    }
    if (term.value.kind === 'Async.Pending') {
      return <PendingFrame>Loading…</PendingFrame>;
    }
    const { Card } = term.value.value.fetch;
    return <Card onSelect={onSelect} />;
  };
});
