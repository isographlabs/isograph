// Query.ChainPage, the page of the Chain tab, and the two fields on User that
// only it selects. `ManagerChain` selects itself: its selection set selects
// `manager { ManagerChain }`. The entities are declared in `HomePage.tsx`.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  type PromiseWrapper,
  readPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from './__isograph/iso';
import type { User } from './HomePage';
import { log } from './log';
import {
  fetchDisposable,
  mapPromiseWrapper,
  mergedSelectionSetOfNullablePromiseWrapper,
  readerSelectionSetOfNullablePromiseWrapper,
} from './promiseHelpers';

// A pointer from a user's record to the record of the user's manager. It is
// written like `bestFriend`, except that it reads the id from `self`. A user
// with no manager has no request. Its wrapper is already resolved to null, so
// nothing is constructed below the field, and a reader gets null.
export const manager = iso(`
  field User.manager to User @disposable
`)(({ self }) => {
  const [wrapper, cancel]: ItemCleanupPair<PromiseWrapper<typeof User | null>> =
    self.managerId == null
      ? [wrapResolvedValue(null), () => {}]
      : fetchDisposable(`/users/${self.managerId}`);
  return [
    {
      noSelectionSet: () =>
        mapPromiseWrapper(wrapper, (record) => record != null),
      mergedSelectionSet: mergedSelectionSetOfNullablePromiseWrapper(wrapper),
      readerSelectionSet: readerSelectionSetOfNullablePromiseWrapper,
    },
    function cleanup() {
      log('destroying', 'manager');
      cancel();
    },
  ];
});

// What `ManagerChain` returns for a user: the user's name, and a wrapper of
// what it returns for the user's manager, or of null when there is none.
type ManagerChainValue = {
  readonly name: string;
  readonly manager: PromiseWrapper<ManagerChainValue | null>;
};

// A field that selects itself through a field with `to`. `manager` leads to
// another user's record, and `ManagerChain` is constructed again on that
// record, so it is constructed once on each user of the chain. The data has no
// cycle. The last user has no manager, so `manager` passes no record there,
// and the recursion ends. The plan of each manager's record is one record
// plan file, whose `manager` step holds that same file.
//
// TypeScript infers a field's output type from its function, and `data` here
// depends on this field's output type, so `tsc` requires the annotation.
export const ManagerChain = iso(`
  field User.ManagerChain {
    name
    manager {
      ManagerChain
    }
  }
`)(({ data }): ManagerChainValue => {
  log('constructing', 'ManagerChain');
  return {
    name: data.name,
    manager: mapPromiseWrapper(
      data.manager,
      (managerData) => managerData?.ManagerChain ?? null,
    ),
  };
});

// One user of the chain: the name, then the user's manager inside a boundary
// of its own, which suspends until the manager's request answers.
function ChainLink({ chain }: { readonly chain: ManagerChainValue }) {
  return (
    <>
      {chain.name}
      <Suspense fallback=", loading manager...">
        <ManagerLink chain={chain} />
      </Suspense>
    </>
  );
}

// The manager of the user of `chain`. A user with no manager has a wrapper
// that is already resolved to null, so this renders nothing and never suspends.
function ManagerLink({ chain }: { readonly chain: ManagerChainValue }) {
  const managerChain = readPromise(chain.manager);
  return managerChain == null ? null : (
    <>
      , who reports to <ChainLink chain={managerChain} />
    </>
  );
}

// The entrypoint of the Chain tab. Its selection set shows:
// - A field that selects itself. `ManagerChain` is selected on the user's
//   record, and its own selection set selects it again on the manager's
//   record. The log shows `constructing ManagerChain` once for each user of
//   the chain.
// - A request waterfall whose depth the data decides. A manager is requested
//   when the user below has arrived, and no request follows the user who has
//   no manager.
// - A record plan file that imports itself. The plan of the user's record
//   has `manager`, `ManagerChain` and what Header selects. The plan of every
//   record below it is one file with `manager`, `name` and `ManagerChain`.
export const ChainPage = iso(`
  field Query.ChainPage {
    Header
    user {
      ManagerChain
    }
  }
`)(({ data }) => {
  log('creating', 'ChainPage');
  const Chain = () => {
    const userData = readPromise(data.user);
    return userData == null ? (
      'No user'
    ) : (
      <ChainLink chain={userData.ManagerChain} />
    );
  };
  return function ChainPageComponent() {
    return (
      <main>
        <data.Header />
        <p>
          <span className="label">Chain:</span>{' '}
          <Suspense fallback="Loading user...">
            <Chain />
          </Suspense>
        </p>
      </main>
    );
  };
});
