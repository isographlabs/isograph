import { iso } from '../../__isograph/iso';
import { log } from '../../log';

const almanackTitle = document.title;

// A field that is not a component. While it exists, the browser tab's title
// starts with the president's name. A page selects it and renders nothing
// for it.
//
// `@disposable` means that the function returns a pair of the field's value
// and a cleanup. The runtime calls the cleanup when the entrypoint that
// constructed the field is destroyed.
export const TabTitle = iso(`
  field President.TabTitle @disposable {
    name
  }
`)(({ data }) => {
  log('creating', 'President.TabTitle');
  document.title = `${data.name} · ${almanackTitle}`;
  return [
    null,
    function cleanup() {
      log('destroying', 'President.TabTitle');
      document.title = almanackTitle;
    },
  ];
});
