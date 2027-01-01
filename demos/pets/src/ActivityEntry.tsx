import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from './__isograph/iso';
import { Text } from './Text';

export const ActivityEntry = iso(`
  field Activity.ActivityEntry {
    time
    when CheckIn {
      location
    }
    when VetVisit {
      reason
    }
  }
`)(({ data }) => {
  return function ActivityEntryComponent() {
    const { time, CheckIn: checkIn, VetVisit: visit } = useCell(data);
    const [date] = readPromise(time).split('T');
    return (
      <li>
        {date}: {checkIn != null && <Text promise={checkIn.location} />}
        {visit != null && <Text promise={visit.reason} />}
      </li>
    );
  };
});
