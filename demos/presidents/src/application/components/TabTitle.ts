import { useCell } from '@isograph/react';
import { useEffect } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

const almanackTitle = document.title;

// While the component is mounted, the browser tab's title starts with the
// president's name.
export const TabTitle = iso(`
  field President.TabTitle @description(
    "Leaving the page restores the original browser tab title."
  ) {
    name
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.name}).TabTitle`);
  return function TabTitleComponent() {
    const { name } = useCell(data);
    useEffect(() => {
      document.title = `${name} · ${almanackTitle}`;
      return () => {
        document.title = almanackTitle;
      };
    }, [name]);
    return null;
  };
});
