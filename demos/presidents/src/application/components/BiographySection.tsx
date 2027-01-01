import { useCell } from '@isograph/react';
import { applyDirectly, readAsync, wrapPromise } from '@isograph/runtime';
import { iso } from '../../__isograph/iso';
import { loaded } from '../../data-layer/latestRecord';
import { log } from '../../log';

export const Biography = iso(`
  field President.Biography to Cell<Async<Result<_>>> @description(
    "The code of the panel is loaded when the field is constructed."
  )
`)(({ self }) => {
  log('constructing', `President(${self}).Biography`);
  const panel = import('./BiographyPanel').then(
    (module) => module.BiographyPanel,
  );
  return applyDirectly(loaded(wrapPromise(panel)));
});

export const BiographySection = iso(`
  field President.BiographySection @description(
    "The section shows the panel as soon as its code is there."
  ) => {
    Biography
  }
`)(({ data, self }) => {
  log('constructing', `President(${self}).BiographySection`);
  return function BiographySectionComponent() {
    const biography = readAsync(useCell(data.Biography));
    if (biography.kind === 'Result.Err') {
      return <div className="biography">The biography did not load.</div>;
    }
    const Panel = biography.value;
    return (
      <div className="biography">
        <Panel />
      </div>
    );
  };
});
