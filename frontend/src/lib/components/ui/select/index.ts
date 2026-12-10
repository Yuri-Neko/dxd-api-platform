import { Select as SelectPrimitive } from 'bits-ui';
import Trigger from './select-trigger.svelte';
import Content from './select-content.svelte';
import Item from './select-item.svelte';
import NativeSelect from './select-native.svelte';

const Root = SelectPrimitive.Root;
const Group = SelectPrimitive.Group;
const GroupHeading = SelectPrimitive.GroupHeading;
const Portal = SelectPrimitive.Portal;

export {
	Root,
	Group,
	GroupHeading,
	Portal,
	Trigger,
	Content,
	Item,
	NativeSelect,
	Root as Select,
	Group as SelectGroup,
	GroupHeading as SelectLabel,
	Portal as SelectPortal,
	Trigger as SelectTrigger,
	Content as SelectContent,
	Item as SelectItem
};
