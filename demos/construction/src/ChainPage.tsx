// Query.ChainPage, the page of the Chain tab, and the field on President that
// only it selects. `PredecessorChain` selects itself: its selection set
// selects `predecessor { PredecessorChain }`. The entities and `predecessor`
// are declared in `HomePage.tsx`.
import { type PromiseWrapper, readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from './__isograph/iso';
import { log } from './log';
import { mapPromiseWrapper } from './promiseHelpers';

// What `PredecessorChain` returns for a president: the president's name, and
// a wrapper of what it returns for the president before, or of null when
// there is none.
type PredecessorChainValue = {
  readonly name: string;
  readonly predecessor: PromiseWrapper<PredecessorChainValue | null>;
};

// A field that selects itself through a field with `to`. `predecessor` leads
// to another president's record, and `PredecessorChain` is constructed again
// on that record, so it is constructed once on each president of the chain.
// The data has no cycle. George Washington has no predecessor: the request
// that `predecessor` sends on his record answers null, so `predecessor` passes
// no record there, and the recursion ends. The plan of each predecessor's
// record is one record plan file, whose `predecessor` step holds that same
// file.
//
// TypeScript infers a field's output type from its function, and `data` here
// depends on this field's output type, so `tsc` requires the annotation.
export const PredecessorChain = iso(`
  field President.PredecessorChain {
    name
    predecessor {
      PredecessorChain
    }
  }
`)(({ data }): PredecessorChainValue => {
  log('constructing', 'PredecessorChain');
  return {
    name: data.name,
    predecessor: mapPromiseWrapper(
      data.predecessor,
      (predecessorData) => predecessorData?.PredecessorChain ?? null,
    ),
  };
});

// One president of the chain: the name, then the president before inside a
// boundary of its own, which suspends until the predecessor's request answers.
function ChainLink({ chain }: { readonly chain: PredecessorChainValue }) {
  return (
    <>
      {chain.name}
      <Suspense fallback=", loading predecessor...">
        <PredecessorLink chain={chain} />
      </Suspense>
    </>
  );
}

// The predecessor of the president of `chain`. It suspends until the
// predecessor's request answers, and renders nothing when the answer is null.
function PredecessorLink({ chain }: { readonly chain: PredecessorChainValue }) {
  const predecessorChain = readPromise(chain.predecessor);
  return predecessorChain == null ? null : (
    <>
      , preceded by <ChainLink chain={predecessorChain} />
    </>
  );
}

// The entrypoint of the Chain tab. Its selection set shows:
// - A field that selects itself. `PredecessorChain` is selected on the
//   featured president's record, and its own selection set selects it again
//   on the predecessor's record. The log shows `constructing PredecessorChain`
//   once for each president of the chain.
// - A request waterfall whose depth the data decides. A predecessor is
//   requested when the president after has arrived. The chain ends when the
//   endpoint answers null, which it does for George Washington's predecessor.
// - A record plan file that imports itself. The plan of the featured
//   president's record has `number`, `predecessor`, `PredecessorChain` and
//   what Header selects. The plan of every record below it is one file with
//   `number`, `predecessor`, `name` and `PredecessorChain`.
//
// The tab sends four requests, each to a URL of its own: /featured-president
// for Thomas Jefferson, /presidents/2 for John Adams, /presidents/1 for
// George Washington and /presidents/0, which answers null.
export const ChainPage = iso(`
  field Query.ChainPage {
    Header
    featuredPresident {
      PredecessorChain
    }
  }
`)(({ data }) => {
  log('creating', 'ChainPage');
  const Chain = () => {
    const presidentData = readPromise(data.featuredPresident);
    return presidentData == null ? (
      'No president'
    ) : (
      <ChainLink chain={presidentData.PredecessorChain} />
    );
  };
  return function ChainPageComponent() {
    return (
      <main>
        <data.Header />
        <p>
          <span className="label">Chain:</span>{' '}
          <Suspense fallback="Loading president...">
            <Chain />
          </Suspense>
        </p>
      </main>
    );
  };
});
