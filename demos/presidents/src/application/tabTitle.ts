import { iso } from '../__isograph/iso';
import { log } from '../log';

const almanackTitle = document.title;

const titles = new Map<symbol, string>();

function showLastTitle(): void {
  document.title = [...titles.values()].at(-1) ?? almanackTitle;
}

export const tabTitle = iso(`
  field President.tabTitle @disposable @description(
    "Leaving the page restores the original browser tab title."
  ) => {
    name
  }
`)(({ data }) => {
  const subject = `President(${data.name}).tabTitle`;
  log('constructing', subject);
  const key = Symbol(subject);
  titles.set(key, `${data.name} · ${almanackTitle}`);
  showLastTitle();
  return [
    null,
    function cleanup() {
      log('destroying', subject);
      titles.delete(key);
      showLastTitle();
    },
  ];
});
