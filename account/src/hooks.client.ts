import type { ClientInit } from '@sveltejs/kit/hooks';
import { accessToken } from '#lib/google.ts';
import { session } from '#lib/session.svelte.ts';

/**
 * As the site opens, before the first page: signs in if Google has just sent
 * the user back, and loads the account. Google returns to `/` with the token
 * in the URL's hash, which the redirect to `/settings` then drops, taking it
 * out of the address bar and the history.
 */
export const init: ClientInit = () => {
	void session.start(accessToken(location.href));
};
