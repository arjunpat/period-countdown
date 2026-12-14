import type { Attachment } from 'svelte/attachments';

/**
 * Animates in, from the style `from` over a quarter of a second, each element
 * it is attached to but the first: what is there as the page opens appears at
 * once. Pages and the tabs of settings come in this way.
 *
 * With `inner`, the elements inside are what animate, each about its own
 * centre: for a wrapper with `display: contents`, which leaves them to lay out
 * as they would alone.
 */
export function entrance(from: Keyframe, { inner = false } = {}): Attachment<HTMLElement> {
	let first = true;
	return (element) => {
		if (first) {
			first = false;
			return;
		}
		for (const target of inner ? element.children : [element]) {
			target.animate([{ ...from, offset: 0 }], { duration: 250, easing: 'ease' });
		}
	};
}
