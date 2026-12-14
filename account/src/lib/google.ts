/** Signing in with Google, which sends the user back here with an access token. */

import { accountOrigin } from './env.ts';

const clientId = '770077939711-hbanoschq9p65gr8st8grsfbku4bsnhl.apps.googleusercontent.com';

/** Google's sign-in page. It returns to `/`, with the token in the URL's hash. */
export const signInUrl =
	'https://accounts.google.com/o/oauth2/auth' +
	`?client_id=${clientId}` +
	`&redirect_uri=${encodeURIComponent(`${accountOrigin}/`)}` +
	'&scope=profile%20email&response_type=token&prompt=select_account';

/** The access token in a URL Google returned to, if it is one. */
export function accessToken(url: string): string | undefined {
	return /[#?&]access_token=([^&]*)/.exec(url)?.[1] || undefined;
}
