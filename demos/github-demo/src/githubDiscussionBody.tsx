import type { ComponentProps } from 'react';
import Markdown, { defaultUrlTransform, type ExtraProps } from 'react-markdown';
import remarkGfm from 'remark-gfm';
import { GithubLink } from './githubNavigation';
import { githubDestinationHref, type GithubNameWithOwner } from './githubRoute';
import type { GithubNodeId, GithubUrl } from './githubViewScalars';
import { githubReferences } from './githubReferences';
export function GithubDiscussionBody({
  body,
  repository,
  githubUrl,
  id,
}: {
  readonly body: string;
  readonly repository: GithubNameWithOwner;
  readonly githubUrl: GithubUrl;
  readonly id: GithubNodeId;
}) {
  return (
    <div className="discussion-body">
      <Markdown
        skipHtml
        remarkPlugins={[remarkGfm]}
        remarkRehypeOptions={{ clobberPrefix: `github-${id}-` }}
        rehypePlugins={[[githubReferences, repository]]}
        urlTransform={resolveUrl.bind(null, githubUrl)}
        components={components}
      >
        {body}
      </Markdown>
    </div>
  );
}

function markdownLink({
  node,
  href,
  ...props
}: ComponentProps<'a'> & ExtraProps) {
  if (href == null || href === '') return <span>{props.children}</span>;
  const path =
    node?.properties['dataGithubReference'] === true
      ? undefined
      : githubDestinationHref(href);
  return path == null ? (
    <a {...props} href={href} />
  ) : (
    <GithubLink {...props} href={path} />
  );
}
function markdownTable({
  node: _node,
  ...props
}: ComponentProps<'table'> & ExtraProps) {
  return (
    <div className="markdown-table">
      <table {...props} />
    </div>
  );
}
const components = { a: markdownLink, table: markdownTable };
function resolveUrl(base: GithubUrl, url: string) {
  const safeUrl = defaultUrlTransform(url);
  if (safeUrl === '' || safeUrl.startsWith('#')) return safeUrl;
  try {
    return new URL(safeUrl, base).href;
  } catch {
    return '';
  }
}
