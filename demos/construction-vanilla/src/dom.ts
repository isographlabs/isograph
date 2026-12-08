// The DOM side of the demo, in place of React. A field that renders has a Component as its value; `boundary` plays the
// role of React's Suspense; `element` builds an element.

/** The value of a field that renders: a function from render props to a new DOM element, opaque to Isograph. */
export type Component<TRenderProps> = (
  renderProps: TRenderProps,
) => HTMLElement;

export type Style = Readonly<Partial<CSSStyleDeclaration>>;

/** A new `tag` element with `style` and `children`. */
export function element<TTag extends keyof HTMLElementTagNameMap>(
  tag: TTag,
  style: Style,
  ...children: ReadonlyArray<Node | string>
): HTMLElementTagNameMap[TTag] {
  const created = document.createElement(tag);
  Object.assign(created.style, style);
  created.append(...children);
  return created;
}

/**
 * A `div` with `style` that shows what `render` returns. `render` reads PromiseWrappers with `readPromise`, which throws
 * the wrapper's promise while it is pending. While a read is pending the div shows `fallback`, and once that promise
 * settles the div calls `render` again and replaces its contents in place. `style` gives the div a fixed size, so the
 * fallback and the rendered element take the same space.
 */
export function boundary(
  style: Style,
  fallback: string,
  render: () => HTMLElement,
): HTMLDivElement {
  const box = element('div', style, fallback);
  const attempt = (): void => {
    try {
      box.replaceChildren(render());
    } catch (thrown) {
      if (!(thrown instanceof Promise)) {
        throw thrown;
      }
      thrown.then(attempt, attempt);
    }
  };
  attempt();
  return box;
}
