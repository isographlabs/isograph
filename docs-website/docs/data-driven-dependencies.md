# Data-driven dependencies

Some data tells you which other data you need. A news feed contains texts, photos and polls. The app needs the votes only if the feed contains a poll, and it needs the code of the chart only then too.

This page builds such a feed. It uses [`match`](./match.md) for the data and `lazy` from React for the code.

## The types

```iso title="src/feed/feed.iso"
struct FeedItem {
  id: String @id
  content: FeedContent
}

enum FeedContent {
  Text(Text)
  Poll(Poll)
}

struct Text {
  body: String
}

struct Poll {
  id: String @id
  question: String
}
```

```ts title="src/feed/feed.ts"
import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { FeedItem } from '../__isograph/types';
import { promisedRecords } from '../data/promisedRecord';
import { request } from '../data/request';

export const feed = iso(`
  field Root.feed to FeedItem @disposable
`)(() => {
  const [wrapper, cancel] = request<ReadonlyArray<FeedItem>>('/api/feed');
  return [promisedRecords(wrapper), cancel];
});

export const id = iso(`
  field FeedItem.id to String
`)(({ self }) => applyDirectly(self.id));

export const content = iso(`
  field FeedItem.content to FeedContent
`)(({ self }) => applyDirectly(self.content));

export const body = iso(`
  field Text.body to String
`)(({ self }) => applyDirectly(self.body));

export const question = iso(`
  field Poll.question to String
`)(({ self }) => applyDirectly(self.question));

export const votes = iso(`
  field Poll.votes @disposable
  "Sends a request for the votes of this poll."
`)(({ self }) => request<ReadonlyArray<number>>(`/api/polls/${self.id}/votes`));
```

`Poll.votes` sends a request of its own. [Fetching data](./external-data-sources.md) contains `request` and `promisedRecords`.

## The data

Each item selects its content with `match`:

```tsx title="src/feed/FeedItemView.tsx"
import { useCell } from '@isograph/react';
import { iso } from '../__isograph/iso';

export const FeedItemView = iso(`
  field FeedItem.FeedItemView {
    match content {
      Text => {
        body
      }
      Poll => {
        PollView
      }
    }
  }
`)(({ data }) => {
  return function FeedItemViewComponent() {
    const { content } = useCell(data);
    switch (content.kind) {
      case 'FeedContent.Text':
        return <p>{content.value.body}</p>;
      case 'FeedContent.Poll':
        return <content.value.PollView />;
    }
  };
});
```

```tsx title="src/feed/PollView.tsx"
import { useCell } from '@isograph/react';
import { lazy, Suspense } from 'react';
import { iso } from '../__isograph/iso';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

const PollChart = lazy(() => import('./PollChart'));

export const PollView = iso(`
  field Poll.PollView {
    question
    votes
  }
`)(({ data }) => {
  return function PollViewComponent() {
    const { question, votes } = useCell(data);
    return (
      <section>
        <h3>{question}</h3>
        <Suspense fallback="Loading…">
          <ReadPromiseWrapper wrapper={votes}>
            {(votes) => <PollChart votes={votes} />}
          </ReadPromiseWrapper>
        </Suspense>
      </section>
    );
  };
});
```

When the feed arrives, Isograph constructs the fields of each item. For a text, it constructs `body`. For a poll, it constructs `PollView` and the fields that `PollView` needs, and `votes` sends its request. This happens before React renders the item. A feed without polls sends no request for votes.

The votes need a second request after the feed, because the browser does not know the polls before the feed arrives. If your server can return the votes together with the feed, declare them as a key of `Poll`.

## The code

`PollChart` is an ordinary component in a file of its own. In a real app it would import a large library:

```tsx title="src/feed/PollChart.tsx"
export default function PollChart({
  votes,
}: {
  readonly votes: ReadonlyArray<number>;
}) {
  return votes.map((count, index) => (
    <progress key={index} max={100} value={count} />
  ));
}
```

[`lazy`](https://react.dev/reference/react/lazy) loads this file when React first renders `PollChart`. A feed without polls does not load it.

Isograph has no directive that loads the code of a field on demand. The generated files import the module of every field that a `fn` literal can reach, in all arms of a `match`. For that reason `PollView.tsx` is always loaded. Keep such a file small, and put the large part behind `lazy`.

In the example, the browser requests the code after the votes have arrived, because React renders `PollChart` only then. To request both at the same time, call `import('./PollChart')` in the function of `PollView` too. The browser loads a module once.

## The feed

```tsx title="src/feed/FeedPage.tsx"
import { useCell } from '@isograph/react';
import { Suspense } from 'react';
import { iso } from '../__isograph/iso';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const FeedPage = iso(`
  field Root.FeedPage {
    feed {
      id
      FeedItemView
    }
  }
`)(({ data }) => {
  return function FeedPageComponent() {
    const { feed } = useCell(data);
    return (
      <Suspense fallback="Loading…">
        <ReadPromiseWrapper wrapper={feed}>
          {(items) =>
            items.map(({ id, FeedItemView }) => <FeedItemView key={id} />)
          }
        </ReadPromiseWrapper>
      </Suspense>
    );
  };
});
```

For a long feed, load the items [page by page](./pagination.md). For data that the user may never look at, [load it on demand](./loadable-fields.md).
