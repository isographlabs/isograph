import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';

const speciesNames = { 'Species.CAT': 'Cat', 'Species.DOG': 'Dog' };

export const PetCard = iso(`
  field Pet.PetCard {
    id
    name
    species
    age
    tagline
  }
`)(({ data }) => {
  return function PetCardComponent() {
    const pet = useCell(data);
    const name = readPromise(pet.name);
    const species = readPromise(pet.species);
    const age = readPromise(pet.age);
    const tagline = readPromise(pet.tagline);
    return (
      <a className="card" href={`#/pets/${pet.id}`}>
        <strong>{name}</strong>
        <span>{tagline}</span>
        <small>
          {speciesNames[species.kind]}, age: {age}
        </small>
      </a>
    );
  };
});
