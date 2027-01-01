import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { iso } from '../../__isograph/iso';
import type { SelectProps } from '../component';
import { EmptyFrame } from './Frame';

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
    const { Card } = readAsync(term.value).fetch;
    return <Card onSelect={onSelect} />;
  };
});
