import type { GithubExplanation } from './githubViewData';
export function Explanation({
  heading,
  explanation,
}: {
  readonly heading: string;
  readonly explanation: GithubExplanation;
}) {
  return (
    <details className="explanation">
      <summary>{heading}</summary>
      <p>{explanation.text}</p>
      {explanation.sources.length > 0 && (
        <ul>
          {explanation.sources.map((source) => (
            <li key={source.href.href}>
              <a href={source.href.href} download={source.download}>
                {source.label}
              </a>
              {source.excerpt != null && source.excerpt !== '' && (
                <pre>
                  <code>{source.excerpt}</code>
                </pre>
              )}
            </li>
          ))}
        </ul>
      )}
    </details>
  );
}
