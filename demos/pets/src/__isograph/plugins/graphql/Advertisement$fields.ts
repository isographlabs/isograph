import * as read from './read';
import type { FieldName, TypeName } from './store';

export const Advertisement$advertiser = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('Advertisement' as TypeName), 'advertiser' as FieldName, [], read.value<string>);
export const Advertisement$message = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.object('Advertisement' as TypeName), 'message' as FieldName, [], read.value<string>);
