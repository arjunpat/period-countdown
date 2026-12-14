import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
	plugins: [
		sveltekit({
			// A single-page app: every path is served `index.html`, and the page
			// routes in the browser.
			adapter: adapter({ fallback: 'index.html' }),
			compilerOptions: { runes: true },
		}),
	],
	// The main site's development build links here.
	server: { port: 8082, strictPort: true },
	preview: { port: 8082, strictPort: true },
	test: {
		include: ['src/**/*.test.ts'],
		setupFiles: ['src/test-setup.ts'],
		// Admin reports count from local midnight: test in a zone that isn't UTC.
		env: { TZ: 'America/Los_Angeles' },
	},
});
