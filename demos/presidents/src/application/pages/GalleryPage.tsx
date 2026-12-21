import { type ReactNode, Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { EmptyFrame, Frame, PendingFrame } from '../components/Frame';
import { NoPredecessor, NotInCollection } from '../components/NoPredecessor';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const GalleryPage = iso(`
  field Root.GalleryPage(
    number: Number,
  )
  "The selected portrait appears between cards for the adjacent presidents."
  {
    president(
      number,
    ) {
      TabTitle,
      Portrait,
      Nameplate,
    },
    predecessor: neighbor(
      number,
      Neighbor.Predecessor,
    ) {
      Card,
    },
    successor: neighbor(
      number,
      Neighbor.Successor,
    ) {
      Card,
    },
    Stepper(
      number,
    ),
  }
`)(({ data }) => {
  log('constructing', 'Root.GalleryPage');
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
              <ReadPromiseWrapper wrapper={data.predecessor}>
                {(predecessor) =>
                  predecessor == null ? (
                    <CardPlaceholder>
                      <EmptyFrame>
                        <NoPredecessor />
                      </EmptyFrame>
                    </CardPlaceholder>
                  ) : (
                    <predecessor.Card onSelect={onSelect} />
                  )
                }
              </ReadPromiseWrapper>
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
              <ReadPromiseWrapper wrapper={data.president}>
                {(president) =>
                  president == null ? (
                    <>
                      <EmptyFrame>No such president.</EmptyFrame>
                      <BlankNameplate />
                    </>
                  ) : (
                    <>
                      <Frame>
                        <president.Portrait width={272} />
                      </Frame>
                      <president.Nameplate />
                    </>
                  )
                }
              </ReadPromiseWrapper>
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
              <ReadPromiseWrapper wrapper={data.successor}>
                {(successor) =>
                  successor == null ? (
                    <CardPlaceholder>
                      <EmptyFrame>
                        <NotInCollection />
                      </EmptyFrame>
                    </CardPlaceholder>
                  ) : (
                    <successor.Card onSelect={onSelect} />
                  )
                }
              </ReadPromiseWrapper>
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
