import { type PromiseWrapper, readPromise } from '@isograph/runtime';
import { type ReactNode, Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { Component, PageProps, SelectProps } from '../component';
import { EmptyFrame, Frame, PendingFrame } from '../components/Frame';
import { NoPredecessor, NotInCollection } from '../components/NoPredecessor';
import { PendingStepper } from '../components/Stepper';

// The page of the Gallery view: one president on show, between the president
// before and the president after.
//
// The page is a field on Presidency, so its entrypoint takes the number of a
// presidency. `president` leads from that number to the president's record,
// and the selections under it are made on that record. The page selects its
// components by name. What each of them needs is written in its own file.
export const GalleryPage = iso(`
  field Presidency.GalleryPage {
    president {
      TabTitle
      Portrait
      Nameplate
      Stepper
      number
      predecessor {
        Card
      }
      successor {
        Card
      }
    }
  }
`)(({ data }) => {
  log('creating', 'Presidency.GalleryPage');
  // `data.president` is a promise of the president's data, or of null when
  // the collection has no such president. Reading it suspends until the
  // request is answered, so it is read inside a Suspense boundary.
  function Gallery({ onSelect }: PageProps) {
    const president = readPromise(data.president);
    if (president == null) {
      return <p className="blank">This page of the Almanack is blank.</p>;
    }
    return (
      <>
        <Wall
          before={
            <Suspense fallback={<AskingFrame />}>
              <Neighbour
                neighbour={president.predecessor}
                onSelect={onSelect}
                none={<NoPredecessor number={president.number} />}
              />
            </Suspense>
          }
          picture={
            <Frame>
              <president.Portrait />
            </Frame>
          }
          plate={<president.Nameplate />}
          after={
            <Suspense fallback={<AskingFrame />}>
              <Neighbour
                neighbour={president.successor}
                onSelect={onSelect}
                none={<NotInCollection />}
              />
            </Suspense>
          }
        />
        <president.Stepper onSelect={onSelect} />
      </>
    );
  }
  return function GalleryPageComponent(props: PageProps) {
    return (
      <main className="gallery-page">
        <Suspense
          fallback={
            <>
              <Wall
                before={<PendingFrame>&nbsp;</PendingFrame>}
                picture={
                  <PendingFrame>The courier is on his way…</PendingFrame>
                }
                after={<PendingFrame>&nbsp;</PendingFrame>}
              />
              <PendingStepper />
            </>
          }
        >
          <Gallery {...props} />
        </Suspense>
      </main>
    );
  };
});

// The wall of the gallery: three places for pictures and one for the plate.
// The places keep their sizes while their contents load.
function Wall({
  before,
  picture,
  plate,
  after,
}: {
  readonly before: ReactNode;
  readonly picture: ReactNode;
  readonly plate?: ReactNode;
  readonly after: ReactNode;
}) {
  return (
    <div className="wall">
      <section className="flank">
        <h3 className="flank-label">Preceded by</h3>
        {before}
      </section>
      <figure className="hero">
        {picture}
        {plate ?? <figcaption className="nameplate nameplate-blank" />}
      </figure>
      <section className="flank">
        <h3 className="flank-label">Succeeded by</h3>
        {after}
      </section>
    </div>
  );
}

function AskingFrame() {
  return <PendingFrame>A courier has gone to ask…</PendingFrame>;
}

// The card of the president before or after, or an empty frame with `none`
// when the endpoint answered null.
function Neighbour({
  neighbour,
  onSelect,
  none,
}: SelectProps & {
  readonly neighbour: PromiseWrapper<{
    readonly Card: Component<SelectProps>;
  } | null>;
  readonly none: ReactNode;
}) {
  const president = readPromise(neighbour);
  return president == null ? (
    <EmptyFrame>{none}</EmptyFrame>
  ) : (
    <president.Card onSelect={onSelect} />
  );
}
