import { iso } from '../../__isograph/iso';
import { log } from '../../log';

const almanackTitle = document.title;

// While the field exists, the browser tab's title starts with the
// president's name.
export const TabTitle = iso(`
  field President.TabTitle @disposable
  "The tab shows the name until cleanup restores the original title."
  {
    name,
  }
`)(({ data }) => {
  log('constructing', 'President.TabTitle');
  document.title = `${data.name} · ${almanackTitle}`;
  return [
    null,
    function cleanup() {
      log('destroying', 'President.TabTitle');
      document.title = almanackTitle;
    },
  ];
});
