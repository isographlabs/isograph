import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

export const NameplateControls = iso(`
  field President.NameplateControls @description(
    "Add or remove the medal on this president’s portraits."
  ) {
    isFavorite
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.name}).NameplateControls`);
  return function NameplateControlsComponent() {
    const { isFavorite } = useCell(data);
    const favorite = useCell(isFavorite) === 'true';
    return (
      <button
        type="button"
        className="favorite-toggle"
        aria-pressed={favorite}
        onClick={() => isFavorite.set(favorite ? 'false' : 'true')}
      >
        <span aria-hidden="true" className="favorite-medal" /> Favorite
      </button>
    );
  };
});
