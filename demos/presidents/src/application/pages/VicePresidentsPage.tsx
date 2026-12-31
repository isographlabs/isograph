import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ErrorBoundary } from '../components/ErrorBoundary';

export const VicePresidentsPage = iso(`
  field Root.VicePresidentsPage(id: String) {
    vicePresidentCount(1805)
    firstVicePresident {
      Nameplate
    }
    vicePresident(id) {
      when Some {
        Nameplate
        RevealHomeState
      }
    }
    vicePresidents {
      id
      Nameplate
    }
  }
`)(({ data }) => {
  log('constructing', 'Root.VicePresidentsPage');

  function Content() {
    const cells = useCell(data);
    const count = readPromise(useCell(cells.vicePresidentCount));
    const first = useCell(cells.firstVicePresident);
    const selected = useCell(cells.vicePresident);
    const all = useCell(cells.vicePresidents);
    const { Nameplate: First } = readPromise(first);
    const { Some: found } = readPromise(selected);
    return (
      <>
        <p>{count} until 1805</p>
        <p>
          First: <First />
        </p>
        <p>
          Selected:{' '}
          {found == null ? (
            'nobody'
          ) : (
            <>
              <found.Nameplate /> <found.RevealHomeState />
            </>
          )}
        </p>
        <ol>
          {readPromise(all).map(({ id, Nameplate }) => (
            <li key={id}>
              <Nameplate />
            </li>
          ))}
        </ol>
      </>
    );
  }

  return function VicePresidentsPageComponent({
    onRetry,
  }: {
    /**
     * Loads the page again, because each call of its top-level `fn` sends a
     * request.
     */
    readonly onRetry: () => void;
  }) {
    return (
      <main>
        <h2 className="headline">Vice presidents</h2>
        <ErrorBoundary
          fallback={() => (
            <div className="next-page">
              <p>The vice presidents did not load.</p>
              <button type="button" className="step" onClick={onRetry}>
                Retry
              </button>
            </div>
          )}
        >
          <Suspense fallback={<p className="blank">Loading…</p>}>
            <Content />
          </Suspense>
        </ErrorBoundary>
      </main>
    );
  };
});

export const VicePresidentNameplate = iso(`
  field VicePresident.Nameplate {
    name
    nickname
  }
`)(({ data, self }) => {
  log('constructing', `VicePresident(${self}).Nameplate`);

  return function VicePresidentNameplateComponent() {
    const cells = useCell(data);
    const name = readPromise(useCell(cells.name));
    const nickname = readPromise(useCell(cells.nickname));
    return nickname.kind === 'Option.None'
      ? name
      : `${name}, “${nickname.value}”`;
  };
});
