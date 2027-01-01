import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';
import { ShowMore } from './ShowMore';
import { Text } from './Text';

export const NewsfeedEntry = iso(`
  field NewsfeedEdge.NewsfeedEntry {
    node {
      when CheckIn {
        location
      }
      when BlogPost {
        title
      }
      when Advertisement {
        message
      }
      loadDetails: fn() => NewsfeedDetails
    }
  }
`)(({ data }) => {
  return function NewsfeedEntryComponent() {
    const node = readPromise(useCell(data).node);
    const { CheckIn: checkIn, BlogPost: post, Advertisement: ad } = node;
    return (
      <li>
        {checkIn != null && 'Check-in: '}
        {checkIn != null && <Text promise={checkIn.location} />}
        {post != null && 'Post: '}
        {post != null && <Text promise={post.title} />}
        {ad != null && 'Advertisement: '}
        {ad != null && <Text promise={ad.message} />}{' '}
        <ShowMore load={node.loadDetails} />
      </li>
    );
  };
});
