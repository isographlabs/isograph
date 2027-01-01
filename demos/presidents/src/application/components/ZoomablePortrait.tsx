import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { zoomLevels } from '../../data-layer/fields';
import { log } from '../../log';

export const ZoomablePortrait = iso(`
  field President.ZoomablePortrait @description(
    "The controls magnify the portrait without enlarging its frame."
  ) => {
    zoom
    Portrait
    ZoomControls
  }
`)(({ data, self }) => {
  log('constructing', `President(${self}).ZoomablePortrait`);
  return function ZoomablePortraitComponent() {
    const zoom = useCell(data.zoom);
    return (
      <span
        className="portrait-zoom"
        style={{ '--zoom': zoom } as React.CSSProperties}
      >
        <data.Portrait width={272} />
        <data.ZoomControls />
      </span>
    );
  };
});

export const ZoomControls = iso(`
  field President.ZoomControls @description(
    "Zoom in half steps from 1× to 3× or return to the original size."
  ) => {
    zoom
  }
`)(({ data, self }) => {
  log('constructing', `President(${self}).ZoomControls`);
  return function ZoomControlsComponent() {
    const zoom = useCell(data.zoom);
    const index = zoomLevels.indexOf(zoom);
    const smaller = zoomLevels[index - 1];
    const larger = zoomLevels[index + 1];
    return (
      <span
        className="zoom-controls"
        role="group"
        aria-label={`Portrait zoom, ${zoom}×`}
      >
        <button
          type="button"
          aria-label="Zoom out"
          title="Zoom out"
          disabled={smaller == null}
          onClick={() => data.zoom.set(smaller ?? zoom)}
        >
          −
        </button>
        <button
          type="button"
          aria-label="Zoom in"
          title="Zoom in"
          disabled={larger == null}
          onClick={() => data.zoom.set(larger ?? zoom)}
        >
          +
        </button>
        <button
          type="button"
          aria-label="Reset zoom"
          title="Reset zoom"
          disabled={zoom === 1}
          onClick={() => data.zoom.set(1)}
        >
          ×
        </button>
      </span>
    );
  };
});
