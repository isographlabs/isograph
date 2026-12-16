// Query.MountRushmorePage, the page of the Mount Rushmore tab. It declares no
// entity and no other field: its selection set selects fields that
// `HomePage.tsx` declares.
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

// The entrypoint of the Mount Rushmore tab. Its selection set shows:
// - A list whose records arrive one by one. Each president is read inside a
//   boundary of its own, so a row shows its president when that president's
//   request has answered. HomePage reads every president inside one boundary.
// - A request waterfall. `predecessor` is selected on the record of each
//   president of the list, so a president's predecessor is requested when
//   that president has arrived.
// - A record that is null. George Washington has no predecessor. On his
//   record `predecessor` requests /presidents/0, which answers null, so its
//   reader gets null and nothing is constructed below it.
// - Record plan files that entrypoints share. `predecessor { name }` has the
//   record plan it has under HomePage's `featuredPresident`, and what Header
//   selects below `name` has the record plans it has in every entrypoint that
//   selects Header. The compiler writes each of those files once, and each
//   plan that needs it imports it.
//
// The tab sends seven requests, each to a URL of its own: /featured-president,
// then /presidents/1, /presidents/16 and /presidents/26 for the presidents of
// the list, then /presidents/0 for George Washington's predecessor,
// /presidents/15 for Abraham Lincoln's and /presidents/25 for Theodore
// Roosevelt's.
//
// The entrypoints share no constructed field. A tab constructs
// `featuredPresident`, `Header` and its page when it is selected, and destroys
// them when another tab is selected.
export const MountRushmorePage = iso(`
  field Query.MountRushmorePage {
    Header
    featuredPresident {
      othersOnMountRushmore {
        name
        yearsInOffice
        predecessor {
          name
        }
      }
    }
  }
`)(({ data }) => {
  log('creating', 'MountRushmorePage');
  const OthersOnMountRushmore = () => {
    const presidentData = readPromise(data.featuredPresident);
    if (presidentData == null) {
      return <p>No president</p>;
    }
    return (
      <ul>
        {presidentData.othersOnMountRushmore.map((other, index) => (
          <li key={index}>
            <Suspense fallback="Loading president...">
              <ReadPromise
                wrapper={other}
                render={(otherData) =>
                  otherData == null ? (
                    'No such president'
                  ) : (
                    <>
                      {otherData.name} ({otherData.yearsInOffice}), predecessor:{' '}
                      <Suspense fallback="Loading predecessor...">
                        <ReadPromise
                          wrapper={otherData.predecessor}
                          render={(predecessorData) =>
                            predecessorData?.name ?? 'No predecessor'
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
  return function MountRushmorePageComponent() {
    return (
      <main>
        <data.Header />
        <Suspense fallback={<p>Loading presidents...</p>}>
          <OthersOnMountRushmore />
        </Suspense>
      </main>
    );
  };
});
