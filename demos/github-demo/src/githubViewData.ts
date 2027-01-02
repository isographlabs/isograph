import type {
  GithubLogin,
  GithubNameWithOwner,
  GithubNumber,
} from './githubRoute';
import type { GithubCommentConnection } from './githubCommentConnection';
import type { loadMoreIssueComments } from './data/loadGithubDiscussionComments';
import type { GithubCursor } from './loadGithubPaginationPage';
import type {
  GithubStarCount,
  GithubUrl,
  GithubNodeId,
} from './githubViewScalars';
export type GithubSource = {
  readonly href: URL;
  readonly label: string;
  readonly excerpt?: string;
  readonly download?: boolean;
};
export type GithubExplanation = {
  readonly text: string;
  readonly sources: ReadonlyArray<GithubSource>;
};
export type GithubRepository = {
  readonly isPrivate: boolean;
  readonly description?: string | null;
  readonly stargazerCount: GithubStarCount;
  readonly url: GithubUrl;
};
export type GithubViewData =
  | {
      readonly kind: 'GithubViewData.Repository';
      readonly nameWithOwner: GithubNameWithOwner;
      readonly repository?: GithubRepository;
    }
  | {
      readonly kind: 'GithubViewData.Profile';
      readonly login: GithubLogin;
      readonly user?: {
        readonly name?: string | null;
        readonly bio?: string | null;
        readonly url: GithubUrl;
      };
    }
  | {
      readonly kind: 'GithubViewData.Discussion';
      readonly tab: 'issues' | 'pulls';
      readonly nameWithOwner: GithubNameWithOwner;
      readonly number: GithubNumber;
      readonly discussion?: {
        readonly id: GithubNodeId;
        readonly title: string;
        readonly body: string;
        readonly comments: GithubCommentConnection;
        readonly loadComments: (
          first: number,
          cursor: GithubCursor | null,
        ) => ReturnType<typeof loadMoreIssueComments>;
        readonly state: 'open' | 'closed' | 'draft' | 'merged';
        readonly url: GithubUrl;
      };
    };
