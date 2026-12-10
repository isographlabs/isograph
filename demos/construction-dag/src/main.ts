// Constructs the OrderSummary entrypoint once, waits for its value, prints it, and destroys the entrypoint. Nothing here
// renders: the fields form a DAG of computations, and executeEntrypoint constructs it the same way it constructs a UI.
import loadOrderSummary from './__isograph/Query/OrderSummary/entrypoint.ts';
import { log } from './log.ts';

log('executeEntrypoint start');
const [summary, cleanup] = loadOrderSummary({ orderId: 'o1' });
log('executeEntrypoint end; waiting for the summary');

const text = await summary.promise;
log(`summary: ${text}`);

log('cleanup start');
cleanup();
log('cleanup end');
