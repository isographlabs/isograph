import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const PetCard = iso(`
  field Pet.PetCard {
    id
    name
    age
    tagline
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const pet = useCell(data);
    const name = readPromise(pet.name);
    const age = readPromise(pet.age);
    const tagline = readPromise(pet.tagline);
    return (
      <a className="card" href={`#/pets/${pet.id}`}>
        <strong>{name}</strong>
        <span>{tagline}</span>
        <small>Age: {age}</small>
      </a>
    );
  };
});
