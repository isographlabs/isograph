// Query.ProfilePage, the page of the Profile tab. It declares no entity and no
// other field: its selection set selects fields that `HomePage.tsx` declares.
import { readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from './__isograph/iso';
import { log } from './log';

// The entrypoint of the Profile tab. Its selection set shows:
// - Aliases. `fullName: name` and `shouted: name { ... }` select one field
//   twice, and the page reads each under its alias. `name` is constructed
//   once on the president's record.
// - A field declared with `to` that is selected without and with a selection
//   set. `fullName` is what `name` returns from `noSelectionSet`, a string,
//   and `shouted` is the object for the selection set under it. Likewise
//   `hasPredecessor` is a wrapper of whether there is a predecessor, and
//   `predecessor` is a wrapper of the object for `{ name yearsInOffice }`.
//   `predecessor` is constructed once, so `/presidents/2` is requested once.
// - A field that two readers read on one record. Header also selects
//   `yearsInOffice` on the president's record, and it selects `name` with the
//   selection set that `shouted` has. `yearsInOffice` is constructed once. The
//   two equal selection sets under `name` are one selection set in the plan,
//   so one object is built on the Name record, and both readers read it.
//
// The tab sends two requests: /featured-president, then /presidents/2.
export const ProfilePage = iso(`
  field Query.ProfilePage {
    Header
    featuredPresident {
      yearsInOffice
      fullName: name
      shouted: name {
        asString {
          uppercase
        }
      }
      hasPredecessor: predecessor
      predecessor {
        name
        yearsInOffice
      }
    }
  }
`)(({ data }) => {
  log('creating', 'ProfilePage');
  const Profile = () => {
    const presidentData = readPromise(data.featuredPresident);
    if (presidentData == null) {
      return 'No president';
    }
    return `${presidentData.fullName} (${presidentData.shouted.asString.uppercase}), ${presidentData.yearsInOffice}`;
  };
  // `hasPredecessor` and `predecessor` are two wrappers of one request, so the
  // two boundaries below resolve together.
  const HasPredecessor = () => {
    const presidentData = readPromise(data.featuredPresident);
    if (presidentData == null) {
      return 'No president';
    }
    return readPromise(presidentData.hasPredecessor) ? 'yes' : 'no';
  };
  const Predecessor = () => {
    const presidentData = readPromise(data.featuredPresident);
    if (presidentData == null) {
      return 'No president';
    }
    const predecessorData = readPromise(presidentData.predecessor);
    return predecessorData == null
      ? 'No predecessor'
      : `${predecessorData.name} (${predecessorData.yearsInOffice})`;
  };
  return function ProfilePageComponent() {
    return (
      <main>
        <data.Header />
        <p>
          <span className="label">Profile:</span>{' '}
          <Suspense fallback="Loading president...">
            <Profile />
          </Suspense>
        </p>
        <p>
          <span className="label">Has a predecessor:</span>{' '}
          <Suspense fallback="Loading predecessor...">
            <HasPredecessor />
          </Suspense>
        </p>
        <p>
          <span className="label">Predecessor:</span>{' '}
          <Suspense fallback="Loading predecessor...">
            <Predecessor />
          </Suspense>
        </p>
      </main>
    );
  };
});
