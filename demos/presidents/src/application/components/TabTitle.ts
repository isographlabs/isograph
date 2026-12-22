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
  const subject = `President(${self.number}).TabTitle`;
  log('constructing', subject);
  document.title = `${data.name} · ${almanackTitle}`;
  return [
    null,
    function cleanup() {
      log('destroying', subject);
      document.title = almanackTitle;
    },
  ];
});
