import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { zoomLevels } from '../../data-layer/fields';
import { log } from '../../log';

export const ZoomablePortrait = iso(`
  field President.ZoomablePortrait @description(
    "The controls magnify the portrait without enlarging its frame."
  ) {
    zoom
    Portrait
    ZoomControls
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.name}).ZoomablePortrait`);
  return function ZoomablePortraitComponent() {
    const selected = useCell(data);
    const zoom = useCell(selected.zoom);
    return (
      <span
        className="portrait-zoom"
        style={{ '--zoom': zoom } as React.CSSProperties}
      >
        <selected.Portrait width={272} />
        <selected.ZoomControls />
      </span>
    );
  };
});

export const ZoomControls = iso(`
  field President.ZoomControls @description(
    "Zoom in half steps from 1× to 3× or return to the original size."
  ) {
    zoom
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.name}).ZoomControls`);
  return function ZoomControlsComponent() {
    const selected = useCell(data);
    const zoom = useCell(selected.zoom);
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
          onClick={() => selected.zoom.set(smaller ?? zoom)}
        >
          −
        </button>
        <button
          type="button"
          aria-label="Zoom in"
          title="Zoom in"
          disabled={larger == null}
          onClick={() => selected.zoom.set(larger ?? zoom)}
        >
          +
        </button>
        <button
          type="button"
          aria-label="Reset zoom"
          title="Reset zoom"
          disabled={zoom === 1}
          onClick={() => selected.zoom.set(1)}
        >
          ×
        </button>
      </span>
    );
  };
});
