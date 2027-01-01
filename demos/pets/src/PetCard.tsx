import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';

export const PetCard = iso(`
  field Pet.PetCard => Cell* Async* Result* {
    id
    name
    age
    tagline
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const card = useCell(data);
    if (card.kind === 'Async.Pending') {
      return <p>Loading…</p>;
    }
    if (card.value.kind === 'Result.Err') {
      return <p>The request failed.</p>;
    }
    const { id, name, age, tagline } = card.value.value;
    return (
      <a className="card" href={`#/pets/${id}`}>
        <strong>{name}</strong>
        <span>{tagline}</span>
        <small>Age: {age}</small>
      </a>
    );
  };
});
