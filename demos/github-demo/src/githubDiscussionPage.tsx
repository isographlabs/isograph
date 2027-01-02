import { GithubLink } from './githubNavigation';
import { githubFullNameHref } from './githubRoute';
import { GithubDiscussionBody } from './githubDiscussionBody';
import { GithubDiscussionComments } from './githubDiscussionComments';
import type { GithubViewData } from './githubViewData';
export function GithubDiscussionPage({
  data,
}: {
  readonly data: Extract<
    GithubViewData,
    { readonly kind: 'GithubViewData.Discussion' }
  >;
}) {
  const { discussion, tab, nameWithOwner } = data;
  const label = tab === 'issues' ? 'Issue' : 'Pull request';
  return (
    <>
      <header className="page-header">
        <nav className="breadcrumbs" aria-label="Breadcrumb">
          <GithubLink href={githubFullNameHref(nameWithOwner)}>
            {nameWithOwner}
          </GithubLink>
        </nav>
        <h1 className="page-heading">
          {discussion?.title ?? label} <span>#{data.number}</span>
        </h1>
        {discussion != null && (
          <div className="row-meta">
            <span className="issue-state" data-state={discussion.state}>
              {discussion.state}
            </span>
            <a href={discussion.url}>Open on GitHub</a>
          </div>
        )}
      </header>
      {discussion != null && (
        <>
          <section className="discussion" aria-label="Description">
            <article className="discussion-item">
              {discussion.body !== '' ? (
                <GithubDiscussionBody
                  repository={nameWithOwner}
                  body={discussion.body}
                  githubUrl={discussion.url}
                  id={discussion.id}
                />
              ) : (
                <p className="discussion-body">No description was provided.</p>
              )}
            </article>
          </section>
          <GithubDiscussionComments
            key={discussion.id}
            repository={nameWithOwner}
            githubUrl={discussion.url}
            firstPage={discussion.comments}
            load={discussion.loadComments}
          />
        </>
      )}
    </>
  );
}
