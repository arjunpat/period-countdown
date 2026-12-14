import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';

export default defineConfig({
	plugins: [svelte()],
	// One script, so there is nothing to preload.
	build: { modulePreload: { polyfill: false } },
	// The account site's development build links back to this port.
	server: { port: 8080, strictPort: true },
	preview: { port: 8080, strictPort: true },
	test: {
		include: ['src/**/*.test.ts'],
		// Schedules are in local time; test in a zone with daylight saving time.
		env: { TZ: 'America/Los_Angeles' },
	},
});
