import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result } from '../../../../types';
import type { Root__IssueDetail__parameters } from './parameters_type';

type Type0__Option = {
  readonly Some: {
    /** Returns a single issue from the current repository by number. */
    readonly issue: {
      readonly Some: {
        /** Identifies the body of the issue. */
        readonly body: string;
        /** Indicates if the object is closed (definition of closed may depend on type) */
        readonly closed: boolean;
        /** A list of comments associated with the Issue. */
        readonly comments: {
          /** A list of nodes. */
          readonly nodes: {
            readonly kind: 'Option.None';
            readonly value: Record<PropertyKey, never>;
          } | {
            readonly kind: 'Option.Some';
            readonly value: ReadonlyArray<{
              readonly Some: {
                /** The body as Markdown. */
                readonly body: string;
                /** The Node ID of the IssueComment object */
                readonly id: string;
              } | null;
            }>;
          };
          /** Information to aid in pagination. */
          readonly pageInfo: {
            /** When paginating forwards, the cursor to continue. */
            readonly endCursor: Option<string>;
            /** When paginating forwards, are there more items? */
            readonly hasNextPage: boolean;
          };
        };
        /** The Node ID of the Issue object */
        readonly id: string;
        /** Identifies the issue number. */
        readonly number: number;
        /** Identifies the issue title. */
        readonly title: string;
      } | null;
    };
  } | null;
};
export type Root__IssueDetail__param = {
  readonly data: ReadonlyCell<
    Result<
      Async<{
        /** Lookup a given repository by the owner and repository name. */
        readonly repository: Type0__Option;
      }>
    >
  >;
  readonly parameters: Root__IssueDetail__parameters;
  readonly self: null;
};
