import type { Attachment } from 'svelte/attachments';

/**
 * Makes an element act as a button, as `{@attach pressable(action)}`: it can
 * be clicked, focused, and pressed with Enter or Space.
 */
export function pressable(action: () => void): Attachment<HTMLElement> {
	return (element) => {
		const onKeyDown = (event: KeyboardEvent) => {
			if (event.key !== 'Enter' && event.key !== ' ') return;
			event.preventDefault();
			action();
		};
		element.setAttribute('role', 'button');
		element.tabIndex = 0;
		element.addEventListener('click', action);
		element.addEventListener('keydown', onKeyDown);
		return () => {
			element.removeAttribute('role');
			element.removeAttribute('tabindex');
			element.removeEventListener('click', action);
			element.removeEventListener('keydown', onKeyDown);
		};
	};
}
