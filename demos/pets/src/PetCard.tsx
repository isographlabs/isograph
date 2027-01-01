import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const PetCard = iso(`
  field Pet.PetCard => Cell* Result* Async* {
    id
    name
    age
    tagline
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const card = useCell(data);
    if (card.kind === 'Result.Err') {
      return <p>The request failed.</p>;
    }
    const { id, name, age, tagline } = readAsync(card.value);
    return (
      <a className="card" href={`#/pets/${id}`}>
        <strong>{name}</strong>
        <span>{tagline}</span>
        <small>Age: {age}</small>
      </a>
    );
  };
});
