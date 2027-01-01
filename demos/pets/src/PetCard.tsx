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
    const name = useCell(data.name);
    const age = useCell(data.age);
    const tagline = useCell(data.tagline);
    if (
      name.kind === 'Async.Pending' ||
      age.kind === 'Async.Pending' ||
      tagline.kind === 'Async.Pending'
    ) {
      return <p>Loading…</p>;
    }
    if (
      name.value.kind === 'Result.Err' ||
      age.value.kind === 'Result.Err' ||
      tagline.value.kind === 'Result.Err'
    ) {
      return <p>The request failed.</p>;
    }
    return (
      <a className="card" href={`#/pets/${data.id}`}>
        <strong>{name.value.value}</strong>
        <span>{tagline.value.value}</span>
        <small>Age: {age.value.value}</small>
      </a>
    );
  };
});
