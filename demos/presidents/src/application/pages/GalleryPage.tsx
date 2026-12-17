import { type PromiseWrapper, readPromise } from '@isograph/runtime';
import { type ReactNode, Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';
import { EmptyFrame, Frame, PendingFrame } from '../components/Frame';
import { NoPredecessor, NotInCollection } from '../components/NoPredecessor';

export const GalleryPage = iso(`
  field Root.GalleryPage(number: Int!) {
    president(number) {
      TabTitle
      Portrait
      Nameplate
    }
    predecessor(number) {
      Card
    }
    successor(number) {
      Card
    }
    Stepper(number)
  }
`)(({ data }) => {
  log('constructing', 'Root.GalleryPage');
  function OnShow() {
    const president = readPromise(data.president);
    if (president == null) {
      return (
        <>
          <EmptyFrame>No such president.</EmptyFrame>
          <BlankNameplate />
        </>
      );
    }
    return (
      <>
        <Frame>
          <president.Portrait width={272} />
        </Frame>
        <president.Nameplate />
      </>
    );
  }
  return function GalleryPageComponent({ onSelect }: SelectProps) {
    return (
      <main className="gallery-page">
        <div className="wall">
          <section className="flank">
            <h3 className="flank-label">Preceded by</h3>
            <Suspense
              fallback={
                <CardPlaceholder>
                  <PendingFrame>Loading…</PendingFrame>
                </CardPlaceholder>
              }
            >
              <Neighbour
                neighbour={data.predecessor}
                onSelect={onSelect}
                none={<NoPredecessor />}
              />
            </Suspense>
          </section>
          <figure className="hero">
            <Suspense
              fallback={
                <>
                  <PendingFrame>Loading…</PendingFrame>
                  <BlankNameplate />
                </>
              }
            >
              <OnShow />
            </Suspense>
          </figure>
          <section className="flank">
            <h3 className="flank-label">Succeeded by</h3>
            <Suspense
              fallback={
                <CardPlaceholder>
                  <PendingFrame>Loading…</PendingFrame>
                </CardPlaceholder>
              }
            >
              <Neighbour
                neighbour={data.successor}
                onSelect={onSelect}
                none={<NotInCollection />}
              />
            </Suspense>
          </section>
        </div>
        <data.Stepper onSelect={onSelect} />
      </main>
    );
  };
});

function BlankNameplate() {
  return <figcaption className="nameplate nameplate-blank" />;
}

function CardPlaceholder({ children }: { readonly children: ReactNode }) {
  return (
    <span className="card card-placeholder">
      {children}
      <span className="card-name">&nbsp;</span>
      <span className="card-meta">&nbsp;</span>
    </span>
  );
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
    <CardPlaceholder>
      <EmptyFrame>{none}</EmptyFrame>
    </CardPlaceholder>
  ) : (
    <president.Card onSelect={onSelect} />
  );
}
