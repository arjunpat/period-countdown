<!-- The top-right corner: a sign-in button, or the account's picture once signed in. -->
<script lang="ts">
	import { openLink, settingsUrl, signInUrl } from '../lib/links';
	import { prefs } from '../lib/prefs.svelte';
	import { pressable } from '../lib/pressable';

	const picture = $derived(prefs.googleAccount?.profile_pic);
	const pictureSize = 70 * (window.devicePixelRatio || 1);
</script>

<div class="account">
	{#if !prefs.googleAccount}
		<button onclick={() => openLink(signInUrl)}>Sign in with Google</button>
	{:else if picture}
		<div
			data-tooltip="Logout"
			aria-label="Account"
			{@attach pressable(() => openLink(settingsUrl))}
		>
			<!-- No referrer: Google's image server refuses requests from some pages, such as localhost. -->
			<img src="{picture}?sz={pictureSize}" alt="" referrerpolicy="no-referrer" />
		</div>
	{/if}
</div>

<style>
	.account {
		position: fixed;
		top: 0;
		right: 0;
		padding: 45px;
		user-select: none;
	}

	button {
		float: right;
		padding: 12px 26px;
		border-radius: 8px;
		background: #1a73f6;
		color: #fff;
		font-family: 'Product Sans';
		font-size: 16px;
		cursor: pointer;
		transition: 0.2s background ease;
	}

	button:hover {
		background: #1362ca;
	}

	img {
		display: block;
		width: 70px;
		height: 70px;
		border-radius: 50%;
		box-shadow:
			0px 2px 10px 0 rgba(0, 0, 0, 0.14),
			0 1px 0px 0 rgba(0, 0, 0, 0.12),
			0px 2px 2px 0px rgba(0, 0, 0, 0.2);
		cursor: pointer;
	}

	img:hover {
		opacity: 0.8;
	}

	@media (max-width: 375px) {
		.account {
			padding: 25px;
		}
	}

	/* The extension's popup. */
	@media only screen and (width: 400px) and (height: 400px) {
		.account {
			padding: 20px;
		}

		button {
			font-size: 14px;
			padding: 10px 20px;
		}

		img {
			width: 50px;
			height: 50px;
		}
	}
</style>
