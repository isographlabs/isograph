import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';

export const HomePage = iso(`
  field Root.HomePage {
    viewer {
      pets {
        id
        PetCard
      }
    }
    pets(
      Option.Some(
        PetFilter {
          species: Option.Some([Species.CAT])
          minimumAge: 0
          hasBestFriend: Option.None
        }
      )
      PetOrder.AGE
      3
      Option.None
    ) {
      edges {
        PetOfEdge
      }
    }
    newsfeed(5, Option.None) {
      edges {
        NewsfeedEntry
      }
    }
    favoritePet {
      PetCard
    }
  }
`)(({ data }) => {
  return function HomePageComponent() {
    const page = useCell(data);
    const viewer = readPromise(page.viewer);
    const youngestCats = readPromise(page.pets);
    const edges = readPromise(youngestCats.edges);
    const newsfeed = readPromise(page.newsfeed);
    const news = readPromise(newsfeed.edges);
    const pets = readPromise(viewer.pets);
    return (
      <>
        <h1>My pets</h1>
        <div className="cards">
          {pets.map(({ id, PetCard }) => (
            <PetCard key={id} />
          ))}
        </div>
        <h2>The youngest cats</h2>
        <div className="cards">
          {edges.map(({ PetOfEdge }, index) => (
            <PetOfEdge key={index} />
          ))}
        </div>
        <h2>News</h2>
        <ul>
          {news.map(({ NewsfeedEntry }, index) => (
            <NewsfeedEntry key={index} />
          ))}
        </ul>
        <h2>The favorite pet of everybody</h2>
        <div className="cards">
          <page.favoritePet.PetCard />
        </div>
      </>
    );
  };
});
