import { type ReactNode, Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { EmptyFrame, Frame, PendingFrame } from '../components/Frame';
import { NoPredecessor, NotInCollection } from '../components/NoPredecessor';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const GalleryPage = iso(`
  field Root.GalleryPage(termNumber: TermNumber)
  "The previous and next presidents flank the selected portrait."
  {
    term(termNumber) {
      when Some {
        president {
          TabTitle
          ZoomablePortrait
          RevealFunFact
        }
        Nameplate
      }
    }
    predecessor: neighbor(termNumber, Neighbor.Predecessor) {
      when Some {
        Card
      }
    }
    successor: neighbor(termNumber, Neighbor.Successor) {
      when Some {
        Card
      }
    }
    Stepper(termNumber)
  }
`)(({ data, parameters: [termNumber] }) => {
  log('constructing', `Root.GalleryPage(${termNumber})`);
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
                {({ Some: predecessor }) =>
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
                  <div className="hero-text" />
                </>
              }
            >
              <ReadPromiseWrapper wrapper={data.term}>
                {({ Some: term }) =>
                  term == null ? (
                    <>
                      <EmptyFrame>No such president.</EmptyFrame>
                      <div className="hero-text" />
                    </>
                  ) : (
                    <>
                      <Frame>
                        <term.president.ZoomablePortrait />
                      </Frame>
                      <div className="hero-text">
                        <term.Nameplate />
                        <term.president.RevealFunFact />
                      </div>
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
                {({ Some: successor }) =>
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

function CardPlaceholder({ children }: { readonly children: ReactNode }) {
  return (
    <span className="card card-placeholder">
      {children}
      <span className="card-name">&nbsp;</span>
      <span className="card-meta">&nbsp;</span>
    </span>
  );
}
