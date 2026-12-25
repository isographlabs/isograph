import { iso } from '../../__isograph/iso';
import { log } from '../../log';

const almanackTitle = document.title;

// The title of each field that exists, in the order in which they appeared.
const titles = new Map<symbol, string>();

function showLastTitle(): void {
  document.title = [...titles.values()].at(-1) ?? almanackTitle;
}

// While the field exists, the browser tab's title starts with the
// president's name.
export const TabTitle = iso(`
  field President.TabTitle @disposable @description(
    "Leaving the page restores the original browser tab title."
  ) {
    name
  }
`)(({ data }) => {
  const subject = `President(${data.getUnsafe().name}).TabTitle`;
  log('constructing', subject);
  const key = Symbol(subject);
  const showName = ({ name }: { readonly name: string }) => {
    titles.set(key, `${name} · ${almanackTitle}`);
    showLastTitle();
  };
  const [selected, unsubscribe] = data.subscribe(showName);
  showName(selected);
  return [
    null,
    function cleanup() {
      log('destroying', subject);
      unsubscribe();
      titles.delete(key);
      showLastTitle();
    },
  ];
});
