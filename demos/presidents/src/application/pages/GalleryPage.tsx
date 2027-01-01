import { useCell } from '@isograph/react';
import type { ReactNode } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { EmptyFrame, Frame, PendingFrame } from '../components/Frame';
import { ReadCell } from '../ReadCell';

export const GalleryPage = iso(`
  field Root.GalleryPage(termId: TermId) @description(
    "The previous and next presidents flank the selected portrait."
  ) => Cell* {
    match term(termId) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            president {
              match fetch {
                Pending => {}
                Ready => match {
                  Err => {}
                  Ok => {
                    tabTitle
                    ZoomablePortrait
                    RevealFunFact
                    BiographySection
                  }
                }
              }
            }
            Nameplate
          }
        }
      }
    }
    predecessor: match neighbor(termId, Neighbor.Predecessor) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            Card
          }
        }
      }
    }
    successor: match neighbor(termId, Neighbor.Successor) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            Card
          }
        }
      }
    }
    Stepper(termId)
  }
`)(({ data, parameters: { termId } }) => {
  log('constructing', `Root.GalleryPage(${termId})`);
  return function GalleryPageComponent({ onSelect }: SelectProps) {
    const selected = useCell(data);
    const predecessor = useCell(selected.predecessor);
    const successor = useCell(selected.successor);
    const neighborCard = (neighbor: typeof predecessor, noneNote: string) => {
      if (neighbor.kind === 'Async.Pending') {
        return (
          <CardPlaceholder>
            <PendingFrame>Loading…</PendingFrame>
          </CardPlaceholder>
        );
      }
      if (neighbor.value.kind === 'Result.Err') {
        return (
          <CardPlaceholder>
            <EmptyFrame>The term did not load.</EmptyFrame>
          </CardPlaceholder>
        );
      }
      if (neighbor.value.value.kind === 'Option.None') {
        return (
          <CardPlaceholder>
            <EmptyFrame>{noneNote}</EmptyFrame>
          </CardPlaceholder>
        );
      }
      const { Card } = neighbor.value.value.value;
      return <Card onSelect={onSelect} />;
    };
    return (
      <main className="gallery-page">
        <div className="wall">
          <section className="flank">
            <h3 className="flank-label">Preceded by</h3>
            {neighborCard(predecessor, 'Someone had to be first')}
          </section>
          <figure className="hero">
            <ReadCell cell={selected.term}>
              {(term) => {
                if (term.kind === 'Async.Pending') {
                  return (
                    <HeroPlaceholder>
                      <PendingFrame>Loading…</PendingFrame>
                    </HeroPlaceholder>
                  );
                }
                if (term.value.kind === 'Result.Err') {
                  return (
                    <HeroPlaceholder>
                      <EmptyFrame>The term did not load.</EmptyFrame>
                    </HeroPlaceholder>
                  );
                }
                if (term.value.value.kind === 'Option.None') {
                  return (
                    <HeroPlaceholder>
                      <EmptyFrame>No such president.</EmptyFrame>
                    </HeroPlaceholder>
                  );
                }
                const { president, Nameplate } = term.value.value.value;
                return (
                  <ReadCell cell={president.fetch}>
                    {(fetch) => {
                      if (fetch.kind === 'Async.Pending') {
                        return (
                          <HeroPlaceholder>
                            <PendingFrame>Loading…</PendingFrame>
                          </HeroPlaceholder>
                        );
                      }
                      if (fetch.value.kind === 'Result.Err') {
                        return (
                          <HeroPlaceholder>
                            <EmptyFrame>The president did not load.</EmptyFrame>
                          </HeroPlaceholder>
                        );
                      }
                      const {
                        ZoomablePortrait,
                        RevealFunFact,
                        BiographySection,
                      } = fetch.value.value;
                      return (
                        <>
                          <Frame>
                            <ZoomablePortrait />
                          </Frame>
                          <div className="hero-text">
                            <Nameplate />
                            <RevealFunFact />
                            <BiographySection />
                          </div>
                        </>
                      );
                    }}
                  </ReadCell>
                );
              }}
            </ReadCell>
          </figure>
          <section className="flank">
            <h3 className="flank-label">Succeeded by</h3>
            {neighborCard(successor, 'Not in the collection')}
          </section>
        </div>
        <selected.Stepper onSelect={onSelect} />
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

function HeroPlaceholder({ children }: { readonly children: ReactNode }) {
  return (
    <>
      {children}
      <div className="hero-text" />
    </>
  );
}
