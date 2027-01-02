import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result } from '../../../../types';
import type { Root__PullRequestDetail__parameters } from './parameters_type';

type Type0__Option = {
  readonly Some: {
    /** Returns a single pull request from the current repository by number. */
    readonly pullRequest: {
      readonly Some: {
        /** The body as Markdown. */
        readonly body: string;
        /** `true` if the pull request is closed */
        readonly closed: boolean;
        /** A list of comments associated with the pull request. */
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
        /** The Node ID of the PullRequest object */
        readonly id: string;
        /** Identifies if the pull request is a draft. */
        readonly isDraft: boolean;
        /** Whether or not the pull request was merged. */
        readonly merged: boolean;
        /** Identifies the pull request number. */
        readonly number: number;
        /** Identifies the pull request title. */
        readonly title: string;
      } | null;
    };
  } | null;
};
export type Root__PullRequestDetail__param = {
  readonly data: ReadonlyCell<
    Result<
      Async<{
        /** Lookup a given repository by the owner and repository name. */
        readonly repository: Type0__Option;
      }>
    >
  >;
  readonly parameters: Root__PullRequestDetail__parameters;
  readonly self: null;
};
