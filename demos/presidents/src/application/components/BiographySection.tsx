import { useCell } from '@isograph/react';
import { wrapPromise } from '@isograph/runtime';
import { iso } from '../../__isograph/iso';
import { latestRecord, loaded } from '../../data-layer/latestRecord';
import { log } from '../../log';

export const Biography = iso(`
  field President.Biography to Async<Result<_>> @description(
    "The code of the panel is loaded when the field is constructed."
  )
`)(({ self }) => {
  log('constructing', `President(${self}).Biography`);
  const panel = import('./BiographyPanel').then(
    (module) => module.BiographyPanel,
  );
  return latestRecord(loaded(wrapPromise(panel)));
});

export const BiographySection = iso(`
  field President.BiographySection @description(
    "The section shows the panel as soon as its code is there."
  ) => Cell* {
    Biography
  }
`)(({ data, self }) => {
  log('constructing', `President(${self}).BiographySection`);
  return function BiographySectionComponent() {
    const selected = useCell(data);
    const biography = useCell(selected.Biography);
    if (biography.kind === 'Async.Pending') {
      return <div className="biography">Loading…</div>;
    }
    if (biography.value.kind === 'Result.Err') {
      return <div className="biography">The biography did not load.</div>;
    }
    const Panel = biography.value.value;
    return (
      <div className="biography">
        <Panel />
      </div>
    );
  };
});
