import type { Element, ElementContent, Root } from 'hast';
import type { GithubNameWithOwner } from './githubRoute';
const references =
  /(?<![\w@/])@[a-z\d](?:[a-z\d-]*[a-z\d])?(?![\w/-])|(?<![\w/#.-])(?:[\w.-]+\/[\w.-]+)?#[1-9]\d*\b/gi;
export function githubReferences(repository: GithubNameWithOwner) {
  return linkText.bind(null, repository);
}
function linkText(
  repository: GithubNameWithOwner,
  mutableParent: Root | Element,
) {
  for (let index = 0; index < mutableParent.children.length; index += 1) {
    const child = mutableParent.children[index];
    if (
      child?.type === 'element' &&
      child.tagName !== 'code' &&
      child.tagName !== 'pre' &&
      child.tagName !== 'a'
    ) {
      linkText(repository, child);
    }
    if (child?.type !== 'text') continue;
    const matches = child.value.matchAll(references);
    const children: Array<ElementContent> = [];
    let offset = 0;
    for (const { 0: text, index: start } of matches) {
      if (start > offset)
        children.push({
          type: 'text',
          value: child.value.slice(offset, start),
        });
      children.push(referenceLink(text, repository));
      offset = start + text.length;
    }
    if (children.length === 0) continue;
    if (offset < child.value.length)
      children.push({ type: 'text', value: child.value.slice(offset) });
    mutableParent.children.splice(index, 1, ...children);
    index += children.length - 1;
  }
}

function referenceLink(text: string, repository: GithubNameWithOwner): Element {
  const hash = text.indexOf('#');
  const href =
    hash < 0
      ? `https://github.com/${text.slice(1)}`
      : `https://github.com/${hash === 0 ? repository : text.slice(0, hash)}/issues/${text.slice(hash + 1)}`;
  return {
    type: 'element',
    tagName: 'a',
    properties: { href, dataGithubReference: hash >= 0 },
    children: [{ type: 'text', value: text }],
  };
}
