import { useCell } from '@isograph/react';
import { iso } from './__isograph/iso';
import { Text } from './Text';

export const NewsfeedDetails = iso(`
  field NewsfeedItem.NewsfeedDetails {
    when CheckIn {
      time
    }
    when BlogPost {
      content
    }
    when Advertisement {
      advertiser
    }
  }
`)(({ data }) => {
  return function NewsfeedDetailsComponent() {
    const {
      CheckIn: checkIn,
      BlogPost: post,
      Advertisement: ad,
    } = useCell(data);
    return (
      <p>
        {checkIn != null && <Text promise={checkIn.time} />}
        {post != null && <Text promise={post.content} />}
        {ad != null && <Text promise={ad.advertiser} />}
      </p>
    );
  };
});
