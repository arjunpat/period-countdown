import { accountOrigin, isExtension } from './env';

const googleClientId = '770077939711-hbanoschq9p65gr8st8grsfbku4bsnhl.apps.googleusercontent.com';

/** Google's sign-in page, which returns to the account site. */
export const signInUrl =
	'https://accounts.google.com/o/oauth2/auth' +
	`?client_id=${googleClientId}` +
	`&redirect_uri=${encodeURIComponent(`${accountOrigin}/`)}` +
	'&scope=profile%20email&response_type=token&prompt=select_account';

export const settingsUrl = `${accountOrigin}/settings`;

/** Follows a link; from the extension's popup, which is too small for other pages, in a new tab. */
export function openLink(url: string): void {
	if (isExtension) window.open(url, '_blank');
	else location.href = url;
}
