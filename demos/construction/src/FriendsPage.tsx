// Query.FriendsPage, the page of the Friends tab. It declares no entity and no
// other field: its selection set selects fields that `HomePage.tsx` declares.
import { type PromiseWrapper, readPromise } from '@isograph/runtime';
import { type ReactNode, Suspense } from 'react';
import { iso } from './__isograph/iso';
import { log } from './log';

// Renders `render` of the value of `wrapper`. It suspends until the wrapper
// resolves, so the boundary around it shows its fallback until then.
function ReadPromise<T>({
  wrapper,
  render,
}: {
  readonly wrapper: PromiseWrapper<T>;
  readonly render: (value: T) => ReactNode;
}): ReactNode {
  return render(readPromise(wrapper));
}

// The entrypoint of the Friends tab. Its selection set shows:
// - A list whose records arrive one by one. Each friend is read inside a
//   boundary of its own, so a row shows its friend when that friend's request
//   has answered. HomePage reads every friend inside one boundary.
// - A request waterfall. `bestFriend` is selected on each friend's record, so
//   a friend's best friend is requested when that friend has arrived.
// - A record that is null. No user has the id of Zoe's best friend, so that
//   request answers null and nothing is constructed below it.
// - Record plan files that entrypoints share. `bestFriend { name }` has the
//   record plan it has under HomePage's `user`, and what Header selects below
//   `name` has the record plans it has in every entrypoint that selects
//   Header. The compiler writes each of those files once, and each plan
//   that needs it imports it.
//
// The entrypoints share no constructed field. A tab constructs `user`,
// `Header` and its page when it is selected, and destroys them when another
// tab is selected.
export const FriendsPage = iso(`
  field Query.FriendsPage {
    Header
    user {
      friends {
        name
        email
        bestFriend {
          name
        }
      }
    }
  }
`)(({ data }) => {
  log('creating', 'FriendsPage');
  const Friends = () => {
    const userData = readPromise(data.user);
    if (userData == null) {
      return <p>No user</p>;
    }
    return (
      <ul>
        {userData.friends.map((friend, index) => (
          <li key={index}>
            <Suspense fallback="Loading friend...">
              <ReadPromise
                wrapper={friend}
                render={(friendData) =>
                  friendData == null ? (
                    'No such user'
                  ) : (
                    <>
                      {friendData.name} ({friendData.email}), best friend:{' '}
                      <Suspense fallback="Loading best friend...">
                        <ReadPromise
                          wrapper={friendData.bestFriend}
                          render={(bestFriendData) =>
                            bestFriendData?.name ?? 'No best friend'
                          }
                        />
                      </Suspense>
                    </>
                  )
                }
              />
            </Suspense>
          </li>
        ))}
      </ul>
    );
  };
  return function FriendsPageComponent() {
    return (
      <main>
        <data.Header />
        <Suspense fallback={<p>Loading friends...</p>}>
          <Friends />
        </Suspense>
      </main>
    );
  };
});
