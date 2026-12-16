// Query.ProfilePage, the page of the Profile tab. It declares no entity and no
// other field: its selection set selects fields that `HomePage.tsx` declares.
import { readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from './__isograph/iso';
import { log } from './log';

// The entrypoint of the Profile tab. Its selection set shows:
// - Aliases. `fullName: name` and `shouted: name { ... }` select one field
//   twice, and the page reads each under its alias. `name` is constructed
//   once on the user's record.
// - A field declared with `to` that is selected without and with a selection
//   set. `fullName` is what `name` returns from `noSelectionSet`, a string,
//   and `shouted` is the object for the selection set under it. Likewise
//   `hasBestFriend` is a wrapper of whether there is a best friend, and
//   `bestFriend` is a wrapper of the object for `{ name email }`.
//   `bestFriend` is constructed once, so `/users/2` is requested once.
// - A field that two readers read on one record. Header also selects `email`
//   on the user's record, and it selects `name` with the selection set that
//   `shouted` has. `email` is constructed once. The two equal selection sets
//   under `name` are one selection set in the plan, so one object is built
//   on the Name record, and both readers read it.
export const ProfilePage = iso(`
  field Query.ProfilePage {
    Header
    user {
      email
      fullName: name
      shouted: name {
        asString {
          uppercase
        }
      }
      hasBestFriend: bestFriend
      bestFriend {
        name
        email
      }
    }
  }
`)(({ data }) => {
  log('creating', 'ProfilePage');
  const Profile = () => {
    const userData = readPromise(data.user);
    if (userData == null) {
      return 'No user';
    }
    return `${userData.fullName} (${userData.shouted.asString.uppercase}), ${userData.email}`;
  };
  // `hasBestFriend` and `bestFriend` are two wrappers of one request, so the
  // two boundaries below resolve together.
  const HasBestFriend = () => {
    const userData = readPromise(data.user);
    if (userData == null) {
      return 'No user';
    }
    return readPromise(userData.hasBestFriend) ? 'yes' : 'no';
  };
  const BestFriend = () => {
    const userData = readPromise(data.user);
    if (userData == null) {
      return 'No user';
    }
    const bestFriendData = readPromise(userData.bestFriend);
    return bestFriendData == null
      ? 'No best friend'
      : `${bestFriendData.name} (${bestFriendData.email})`;
  };
  return function ProfilePageComponent() {
    return (
      <main>
        <data.Header />
        <p>
          <span className="label">Profile:</span>{' '}
          <Suspense fallback="Loading user...">
            <Profile />
          </Suspense>
        </p>
        <p>
          <span className="label">Has a best friend:</span>{' '}
          <Suspense fallback="Loading best friend...">
            <HasBestFriend />
          </Suspense>
        </p>
        <p>
          <span className="label">Best friend:</span>{' '}
          <Suspense fallback="Loading best friend...">
            <BestFriend />
          </Suspense>
        </p>
      </main>
    );
  };
});
