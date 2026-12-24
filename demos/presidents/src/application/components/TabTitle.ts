import { iso } from '../../__isograph/iso';
import { log } from '../../log';

const almanackTitle = document.title;

// While the field exists, the browser tab's title starts with the
// president's name.
export const TabTitle = iso(`
  field President.TabTitle @disposable
  "Leaving the page restores the original browser tab title."
  {
    name
  }
`)(({ data, self }) => {
  const subject = `President(${self.name}).TabTitle`;
  log('constructing', subject);
  const showName = ({ name }: { readonly name: string }) => {
    document.title = `${name} · ${almanackTitle}`;
  };
  const [selected, unsubscribe] = data.subscribe(showName);
  showName(selected);
  return [
    null,
    function cleanup() {
      log('destroying', subject);
      unsubscribe();
      document.title = almanackTitle;
    },
  ];
});
