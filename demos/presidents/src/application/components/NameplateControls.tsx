import { useValue } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

export const NameplateControls = iso(`
  field President.NameplateControls
  "Mark this president as a favorite or reset the portrait to its original size."
  {
    isFavorite
    zoom
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.number}).NameplateControls`);
  return function NameplateControlsComponent() {
    const favorite = useValue(data.isFavorite) === 'true';
    const zoom = useValue(data.zoom);
    return (
      <span className="nameplate-tools">
        <button
          type="button"
          aria-pressed={favorite}
          onClick={() => data.isFavorite.set(favorite ? 'false' : 'true')}
        >
          <span aria-hidden="true" className="favorite-medal" /> Favorite
        </button>
        <span aria-live="polite">{zoom}×</span>
        <button
          type="button"
          disabled={zoom === 1}
          onClick={() => data.zoom.set(1)}
        >
          Reset zoom
        </button>
      </span>
    );
  };
});
