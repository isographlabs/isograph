import { type PromiseWrapper, readPromise } from '@isograph/runtime';
import { type ReactNode, Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';
import { EmptyFrame, Frame, PendingFrame } from '../components/Frame';
import { NoPredecessor, NotInCollection } from '../components/NoPredecessor';
import { PendingStepper } from '../components/Stepper';

export const GalleryPage = iso(`
  field Root.GalleryPage(number: Int!) {
    president(number) {
      TabTitle
      Portrait
      Nameplate
      Stepper
      predecessor {
        Card
      }
      successor {
        Card
      }
    }
  }
`)(({ data }) => {
  log('constructing', 'Root.GalleryPage');
  function Gallery({ onSelect }: SelectProps) {
    const president = readPromise(data.president);
    if (president == null) {
      return <p className="blank">No such president.</p>;
    }
    return (
      <>
        <Wall
          before={
            <Suspense fallback={<AskingFrame />}>
              <Neighbour
                neighbour={president.predecessor}
                onSelect={onSelect}
                none={<NoPredecessor />}
              />
            </Suspense>
          }
          picture={
            <Frame>
              <president.Portrait width={272} />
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
  return function GalleryPageComponent(props: SelectProps) {
    return (
      <main className="gallery-page">
        <Suspense
          fallback={
            <>
              <Wall
                before={<PendingFrame>&nbsp;</PendingFrame>}
                picture={<PendingFrame>Loading…</PendingFrame>}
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
  return <PendingFrame>Loading…</PendingFrame>;
}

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
