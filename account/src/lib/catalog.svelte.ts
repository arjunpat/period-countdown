/** The lists that settings choose from, each loaded when it is first needed. */

import { api, type School, type Theme } from './api.ts';
import { failure } from './failure.svelte.ts';

class Catalog {
	schools = $state.raw<readonly School[]>([]);
	themes = $state.raw<readonly Theme[]>([]);

	loadSchools = once(async () => {
		this.schools = await api.schools();
	});

	loadThemes = once(async () => {
		this.themes = await api.themes();
	});
}

/** Runs `load` the first time it is called, reporting it if it fails; later calls do nothing. */
function once(load: () => Promise<void>): () => void {
	let started = false;
	return () => {
		if (started) return;
		started = true;
		load().catch(() => {
			failure.report();
		});
	};
}

export const catalog = new Catalog();
