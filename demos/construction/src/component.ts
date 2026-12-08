import type { ReactNode } from 'react';

/** The value of a field that renders: a React component, opaque to Isograph. */
export type Component<TRenderProps> = (renderProps: TRenderProps) => ReactNode;
