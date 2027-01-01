import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

export const NameplateControls = iso(`
  field President.NameplateControls @description(
    "Add or remove the medal on this president’s portraits."
  ) => {
    isFavorite
  }
`)(({ data, self }) => {
  log('constructing', `President(${self}).NameplateControls`);
  return function NameplateControlsComponent() {
    const favorite = useCell(data.isFavorite) === 'true';
    return (
      <button
        type="button"
        className="favorite-toggle"
        aria-pressed={favorite}
        onClick={() => data.isFavorite.set(favorite ? 'false' : 'true')}
      >
        <span aria-hidden="true" className="favorite-medal" /> Favorite
      </button>
    );
  };
});
