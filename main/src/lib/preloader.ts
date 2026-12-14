/**
 * The spinner in index.html, which covers the page until the countdown can
 * show. It is part of the HTML so it shows before any script has loaded.
 */

/**
 * Removes the spinner: at once if it may not have been seen yet, as when the
 * page starts from data kept on the device, or else fading out.
 */
export function hidePreloader({ instantly }: { instantly: boolean }): void {
	const preloader = document.getElementById('preloader');
	if (!preloader || preloader.dataset.hidden) return;
	preloader.dataset.hidden = 'true';

	if (instantly) {
		preloader.remove();
		return;
	}
	const spinner = preloader.firstElementChild as HTMLElement | null;
	if (spinner) spinner.style.opacity = '0';
	preloader.style.opacity = '0';
	preloader.style.pointerEvents = 'none';
	setTimeout(() => preloader.remove(), 2000);
}
