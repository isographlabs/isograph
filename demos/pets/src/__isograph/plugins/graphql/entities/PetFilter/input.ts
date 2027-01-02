import type { ArgumentName } from '@isograph/runtime';
import type { ConvertInput } from '../../store';
import { inputList } from '../../inputList';
import { inputObject } from '../../inputObject';
import { inputOption } from '../../inputOption';
import { Species$input } from '../../entities/Species/input';

export const PetFilter$input: ConvertInput = (value) =>
  inputObject(value, [{ name: 'hasBestFriend' as ArgumentName, convert: inputOption((value) => value) }, { name: 'minimumAge' as ArgumentName, convert: (value) => value }, { name: 'species' as ArgumentName, convert: inputOption(inputList(Species$input)) }]);
