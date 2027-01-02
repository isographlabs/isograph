declare const githubUrlBrand: unique symbol;
export type GithubUrl = string & { readonly [githubUrlBrand]: true };

declare const githubNodeIdBrand: unique symbol;
export type GithubNodeId = string & { readonly [githubNodeIdBrand]: true };

declare const githubStarCountBrand: unique symbol;
export type GithubStarCount = number & {
  readonly [githubStarCountBrand]: true;
};
