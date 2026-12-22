import { useValue } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

export const ZoomablePortrait = iso(`
  field President.ZoomablePortrait
  "Click the portrait to switch between 1× and 2× magnification."
  {
    zoom
    Portrait
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.number}).ZoomablePortrait`);
  return function Zoom() {
    const zoom = useValue(data.zoom);
    return (
      <button
        type="button"
        className="portrait-zoom"
        aria-label="Zoom portrait"
        aria-pressed={zoom === 2}
        title={zoom === 1 ? 'Zoom in' : 'Zoom out'}
        onClick={() => data.zoom.set(zoom === 1 ? 2 : 1)}
      >
        <data.Portrait width={272} />
      </button>
    );
  };
});
