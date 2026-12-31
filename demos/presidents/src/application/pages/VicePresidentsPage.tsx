import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

export const VicePresidentsPage = iso(`
  field Root.VicePresidentsPage {
    vicePresidentCount(1805)
  }
`)(({ data }) => {
  log('constructing', 'Root.VicePresidentsPage');

  function Content() {
    const cells = useCell(data);
    const count = readPromise(useCell(cells.vicePresidentCount));
    return <p>{count} until 1805</p>;
  }

  return function VicePresidentsPageComponent() {
    return (
      <main>
        <h2 className="headline">Vice presidents</h2>
        <Suspense fallback={<p className="blank">Loading…</p>}>
          <Content />
        </Suspense>
      </main>
    );
  };
});
