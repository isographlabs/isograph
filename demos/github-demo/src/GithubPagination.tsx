import { useLayoutEffect, useMemo, useRef, type MutableRefObject } from 'react';
import { useGithubNavigationContext } from './GithubNavigationContext';
import './githubPagination.css';

type PaginationProps = {
  readonly loadMore?: () => void;
  readonly loading: boolean;
  readonly error?: string;
};

type ObserverRef = MutableRefObject<IntersectionObserver | null>;

function loadVisiblePage(
  observerRef: ObserverRef,
  loadMore: () => void,
  entries: ReadonlyArray<IntersectionObserverEntry>,
  observer: IntersectionObserver,
) {
  if (
    observerRef.current !== observer ||
    !entries.some(
      (entry) =>
        entry.isIntersecting && entry.target.closest('[hidden]') == null,
    )
  )
    return;
  observer.disconnect();
  observerRef.current = null;
  loadMore();
}

function observePagination(
  mutableObserverRef: ObserverRef,
  mutableElementRef: MutableRefObject<HTMLDivElement | null>,
  loadMore: (() => void) | undefined,
  element: HTMLDivElement | null,
) {
  mutableElementRef.current = element;
  mutableObserverRef.current?.disconnect();
  mutableObserverRef.current = null;
  if (
    element == null ||
    loadMore == null ||
    typeof IntersectionObserver === 'undefined'
  )
    return;
  const observer = new IntersectionObserver(
    loadVisiblePage.bind(null, mutableObserverRef, loadMore),
    { rootMargin: '180px' },
  );
  mutableObserverRef.current = observer;
  observer.observe(element);
}

export function GithubPagination({
  loadMore,
  loading,
  error,
}: PaginationProps) {
  const { restoreScroll } = useGithubNavigationContext();
  const elementRef = useRef<HTMLDivElement | null>(null);
  useLayoutEffect(() => {
    if (
      elementRef.current != null &&
      elementRef.current.closest('[hidden]') == null
    )
      restoreScroll();
  });
  const observerRef = useRef<IntersectionObserver | null>(null);
  const next = loading || error != null ? undefined : loadMore;
  const observe = useMemo(
    () => observePagination.bind(null, observerRef, elementRef, next),
    [next],
  );
  return (
    <div className="github-pagination" ref={observe}>
      {error != null && <p role="alert">{error}</p>}
      {loading ? (
        <p role="status">Loading…</p>
      ) : (
        loadMore != null && (
          <button type="button" onClick={loadMore}>
            {error == null ? 'Load more' : 'Retry'}
          </button>
        )
      )}
    </div>
  );
}
