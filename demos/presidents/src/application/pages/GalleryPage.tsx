import { type ReactNode, Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { EmptyFrame, Frame, PendingFrame } from '../components/Frame';
import { NoPredecessor, NotInCollection } from '../components/NoPredecessor';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const GalleryPage = iso(`
  field Root.GalleryPage(presidentNumber: PresidentNumber)
  "The previous and next presidents flank the selected portrait."
  {
    president(presidentNumber) {
      when Some {
        TabTitle
        ZoomablePortrait
        RevealFunFact
        Nameplate
      }
    }
    predecessor: neighbor(presidentNumber, Neighbor.Predecessor) {
      when Some {
        Card
      }
    }
    successor: neighbor(presidentNumber, Neighbor.Successor) {
      when Some {
        Card
      }
    }
    Stepper(presidentNumber)
  }
`)(({ data, parameters: [presidentNumber] }) => {
  log('constructing', `Root.GalleryPage(${presidentNumber})`);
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
              <ReadPromiseWrapper wrapper={data.president}>
                {({ Some: president }) =>
                  president == null ? (
                    <>
                      <EmptyFrame>No such president.</EmptyFrame>
                      <div className="hero-text" />
                    </>
                  ) : (
                    <>
                      <Frame>
                        <president.ZoomablePortrait />
                      </Frame>
                      <div className="hero-text">
                        <president.Nameplate />
                        <president.RevealFunFact />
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
