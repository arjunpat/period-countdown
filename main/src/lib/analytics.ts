import { api, type PageView } from './api';
import { report } from './errors';

type Timings = Pick<PageView, 'dns' | 'dc' | 'pc' | 'rt' | 'ttfb' | 'tti'>;
type Details = Partial<Omit<PageView, keyof Timings | 'referrer'>>;

/**
 * Sends one record of the page view: what the page showed and how fast it
 * loaded. It goes once the school, period and page are known, and the page
 * has finished loading.
 */
class Analytics {
	#details: Details = {};
	#sent = false;

	set<K extends keyof Details>(key: K, value: Details[K]): void {
		this.#details[key] = value;
		void this.#send();
	}

	/** Records that the page view ended, if its start was recorded. */
	leaving(): void {
		if (!this.#sent) return;
		api.leaving().catch(() => {
			// Lost as the page closed.
		});
	}

	async #send(): Promise<void> {
		const { pathname, version, school, period } = this.#details;
		if (this.#sent || !pathname || !version || !school || !period) return;
		this.#sent = true;

		try {
			const timings = await pageLoadTimings();
			const result = await api.pageView({
				...this.#details,
				pathname,
				version,
				school,
				period,
				...timings,
				referrer: document.referrer,
			});
			if (!result.success) report(result, 'analytics');
		} catch (error) {
			report(error, 'analytics');
		}
	}
}

export const analytics = new Analytics();

/** How long the page took to load (ms), once its load event has finished. */
async function pageLoadTimings(): Promise<Timings> {
	for (;;) {
		/* eslint-disable @typescript-eslint/no-deprecated --
			Its replacement has no `domLoading`, which the analytics have always measured from. */
		const t = performance.timing;
		const timings = {
			dns: t.domainLookupEnd - t.domainLookupStart,
			dc: t.domComplete - t.domLoading,
			pc: t.loadEventEnd - t.navigationStart,
			rt: t.responseEnd - t.requestStart,
			ttfb: t.responseStart - t.navigationStart,
			tti: t.domInteractive - t.domLoading,
		};
		/* eslint-enable @typescript-eslint/no-deprecated */
		// Before the load event ends, its time is 0 and the page load's length negative.
		if (!Object.values(timings).some((ms) => ms < 0)) return timings;
		await new Promise((resolve) => setTimeout(resolve, 1000));
	}
}
