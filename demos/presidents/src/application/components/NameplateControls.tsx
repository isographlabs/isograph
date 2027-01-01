import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

export const NameplateControls = iso(`
  field President.NameplateControls @description(
    "Add or remove the medal on this president’s portraits."
  ) => {
    isFavorite
    toggleFavorite
  }
`)(({ data, self }) => {
  log('constructing', `President(${self}).NameplateControls`);
  return function NameplateControlsComponent() {
    const favorite = useCell(data.isFavorite);
    return (
      <button
        type="button"
        className="favorite-toggle"
        aria-pressed={favorite}
        onClick={data.toggleFavorite}
      >
        <span aria-hidden="true" className="favorite-medal" /> Favorite
      </button>
    );
  };
});
