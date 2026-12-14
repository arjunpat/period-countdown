import { describe, expect, test } from 'vitest';
import { accessToken, signInUrl } from './google.ts';

describe('accessToken', () => {
	test('from the hash Google returns with', () => {
		expect(
			accessToken(
				'https://account.periods.io/#access_token=ya29.a0-b_c&token_type=Bearer&expires_in=3599',
			),
		).toBe('ya29.a0-b_c');
	});

	test('wherever it is among the parameters', () => {
		expect(accessToken('https://account.periods.io/#state=x&access_token=ya29.abc')).toBe(
			'ya29.abc',
		);
		expect(accessToken('https://account.periods.io/?access_token=ya29.abc')).toBe('ya29.abc');
	});

	test('none without one', () => {
		expect(accessToken('https://account.periods.io/settings')).toBeUndefined();
		expect(accessToken('https://account.periods.io/#access_token=')).toBeUndefined();
		expect(accessToken('https://account.periods.io/#error=access_denied')).toBeUndefined();
	});
});

test('Google returns to this site', () => {
	const url = new URL(signInUrl);
	expect(url.origin).toBe('https://accounts.google.com');
	expect(url.searchParams.get('redirect_uri')).toBe('http://localhost:8082/');
	expect(url.searchParams.get('response_type')).toBe('token');
	expect(url.searchParams.get('scope')).toBe('profile email');
});
