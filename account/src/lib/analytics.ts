/**
 * Google Analytics (GA4): a page view for each page the site shows, in
 * production only. Nothing identifies the user: no account or email, no
 * Google signals and no ad personalization.
 *
 * The site counts each page itself, as it is shown, so the web stream's
 * enhanced measurement must not also count "page changes based on browser
 * history events" (Admin › Data streams › the stream › Enhanced measurement).
 */

import { production } from './env.ts';

/** The GA4 web stream's measurement ID, `G-` and ten characters. */
const measurementId = 'G-R51S65469Y';

declare global {
	interface Window {
		dataLayer?: unknown[];
	}
}

let started = false;

/** Counts a view of the page shown now. The first also loads Google's script. */
export function countPageView(): void {
	if (!production) return;
	if (!started) {
		started = true;
		start(measurementId);
	}
	gtag('event', 'page_view', {
		// Without the hash, which holds Google's token as the user signs in.
		page_location: location.origin + location.pathname + location.search,
		page_title: document.title,
	});
}

function start(id: string): void {
	gtag('js', new Date());
	gtag('config', id, {
		send_page_view: false,
		allow_google_signals: false,
		allow_ad_personalization_signals: false,
	});

	// Once the page has loaded, so as not to slow it; the commands before wait for it.
	const load = (): void => {
		const script = document.createElement('script');
		script.async = true;
		script.src = `https://www.googletagmanager.com/gtag/js?id=${id}`;
		document.head.append(script);
	};
	if (document.readyState === 'complete') load();
	else addEventListener('load', load, { once: true });
}

/** Queues a command for Google's script. */
const gtag: (...command: unknown[]) => void = function () {
	// eslint-disable-next-line prefer-rest-params -- The script reads `arguments` objects, not arrays.
	(window.dataLayer ??= []).push(arguments);
};
