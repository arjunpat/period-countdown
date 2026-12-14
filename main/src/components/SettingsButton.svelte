<!-- The bottom-right corner: a button to the account site's settings. -->
<script lang="ts">
	import { isExtension } from '../lib/env';
	import { openLink, settingsUrl, signInUrl } from '../lib/links';
	import { prefs } from '../lib/prefs.svelte';
	import { pressable } from '../lib/pressable';

	let { width }: { width: number } = $props();

	/** The icon takes the theme's last background color, as in "linear-gradient(45deg, #fff, #000)". */
	const iconColor = $derived.by(() => {
		const background = prefs.theme.b;
		return background.substring(background.lastIndexOf('#'), background.lastIndexOf(')'));
	});

	function openSettings() {
		openLink(prefs.googleAccount ? settingsUrl : signInUrl);
	}
</script>

<div class="settings" style:padding={isExtension ? undefined : `${Math.min(45, width / 18)}px`}>
	<div
		class="button"
		data-tooltip="Settings"
		aria-label="Settings"
		style:background={prefs.theme.t}
		style:padding={isExtension ? undefined : `${Math.min(18, width / 28)}px`}
		{@attach pressable(openSettings)}
	>
		<i class="material-icons" aria-hidden="true" style:color={iconColor}>settings</i>
	</div>
</div>

<style>
	.settings {
		position: fixed;
		bottom: 0;
		right: 0;
		padding: 45px;
	}

	.button {
		padding: 18px;
		border-radius: 50%;
		box-shadow:
			0 6px 10px 0 rgba(0, 0, 0, 0.14),
			0 1px 18px 0 rgba(0, 0, 0, 0.12),
			0 3px 5px -1px rgba(0, 0, 0, 0.2);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.button:hover {
		box-shadow:
			0 8px 10px 1px rgba(0, 0, 0, 0.14),
			0 3px 14px 2px rgba(0, 0, 0, 0.12),
			0 5px 5px -3px rgba(0, 0, 0, 0.2);
		opacity: 0.88;
	}

	i {
		color: black;
		font-size: 40px;
		cursor: pointer;
		user-select: none;
	}

	/* The extension's popup. */
	@media only screen and (width: 400px) and (height: 400px) {
		.settings {
			padding: 20px;
		}

		.button {
			padding: 12px;
		}

		i {
			font-size: 30px;
		}
	}
</style>
