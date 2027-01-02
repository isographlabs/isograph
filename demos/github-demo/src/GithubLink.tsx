import type { CleanupFn } from '@isograph/disposable-types';
import { useMemo } from 'react';
import type {
  ComponentPropsWithoutRef,
  PointerEvent,
  FocusEvent,
  MouseEvent,
} from 'react';
import {
  useGithubNavigationContext,
  type GithubNavigation,
} from './GithubNavigationContext';
import type { GithubHref } from './githubRoute';

type GithubLinkProps = Omit<ComponentPropsWithoutRef<'a'>, 'href'> & {
  readonly href: GithubHref;
  readonly rowId?: GithubHref;
};

type LinkIntents = {
  readonly href: GithubHref;
  hover?: CleanupFn;
  focus?: CleanupFn;
};

function endIntent(mutableIntents: LinkIntents, trigger: 'hover' | 'focus') {
  mutableIntents[trigger]?.();
  mutableIntents[trigger] = undefined;
}

function onPointerLeave(
  mutableIntents: LinkIntents,
  props: GithubLinkProps,
  event: PointerEvent<HTMLAnchorElement>,
) {
  endIntent(mutableIntents, 'hover');
  props.onPointerLeave?.(event);
}

function onBlur(
  mutableIntents: LinkIntents,
  props: GithubLinkProps,
  event: FocusEvent<HTMLAnchorElement>,
) {
  endIntent(mutableIntents, 'focus');
  props.onBlur?.(event);
}

function onAnchor(
  mutableIntents: LinkIntents,
  anchor: HTMLAnchorElement | null,
) {
  if (anchor != null) return;
  endIntent(mutableIntents, 'hover');
  endIntent(mutableIntents, 'focus');
}

function onPointerEnter(
  mutableIntents: LinkIntents,
  navigation: GithubNavigation,
  props: GithubLinkProps,
  event: PointerEvent<HTMLAnchorElement>,
) {
  props.onPointerEnter?.(event);
  if (!event.defaultPrevented && event.pointerType !== 'touch')
    mutableIntents.hover ??= navigation.prefetch(mutableIntents.href, 'hover');
}

function onFocus(
  mutableIntents: LinkIntents,
  navigation: GithubNavigation,
  props: GithubLinkProps,
  event: FocusEvent<HTMLAnchorElement>,
) {
  props.onFocus?.(event);
  if (event.defaultPrevented) return;
  if (props.rowId != null) navigation.selectRow(props.rowId);
  if (event.currentTarget.matches(':focus-visible'))
    mutableIntents.focus ??= navigation.prefetch(mutableIntents.href, 'focus');
}

function onClick(
  navigation: GithubNavigation,
  props: GithubLinkProps,
  event: MouseEvent<HTMLAnchorElement>,
) {
  props.onClick?.(event);
  const anchor = event.currentTarget;
  if (
    event.defaultPrevented ||
    event.button !== 0 ||
    event.metaKey ||
    event.ctrlKey ||
    event.shiftKey ||
    event.altKey
  )
    return;
  if (
    (anchor.target !== '' && anchor.target !== '_self') ||
    anchor.hasAttribute('download')
  )
    return;
  event.preventDefault();
  if (props.rowId != null) navigation.selectRow(props.rowId);
  navigation.open(props.href);
}

export function GithubLink(props: GithubLinkProps) {
  const navigation = useGithubNavigationContext();
  const intents = useMemo<LinkIntents>(
    () => ({ href: props.href }),
    [props.href],
  );
  const ref = useMemo(() => onAnchor.bind(null, intents), [intents]);
  const { rowId, ...anchor } = props;
  return (
    <a
      {...anchor}
      ref={ref}
      data-github-row={rowId}
      data-selected={
        rowId != null && rowId === navigation.selectedRow ? '' : undefined
      }
      onPointerEnter={onPointerEnter.bind(null, intents, navigation, props)}
      onFocus={onFocus.bind(null, intents, navigation, props)}
      onPointerLeave={onPointerLeave.bind(null, intents, props)}
      onBlur={onBlur.bind(null, intents, props)}
      onClick={onClick.bind(null, navigation, props)}
    />
  );
}
