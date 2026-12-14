<script lang="ts">
	import Account from './components/Account.svelte';
	import Countdown from './components/Countdown.svelte';
	import Modal from './components/Modal.svelte';
	import NotificationsPrompt from './components/NotificationsPrompt.svelte';
	import ProgressBar from './components/ProgressBar.svelte';
	import SettingsButton from './components/SettingsButton.svelte';
	import Toast from './components/Toast.svelte';
	import { countdown, overlays } from './lib/app.svelte';
	import { homeOrigin, isExtension } from './lib/env';
	import { openLink } from './lib/links';
	import { prefs } from './lib/prefs.svelte';

	const extensionUrl =
		'https://chromewebstore.google.com/detail/period-countdown/enpponilfcooflcegkodmpdgboooohjm';

	let width = $state(window.innerWidth);
</script>

<svelte:window bind:innerWidth={width} />

<ProgressBar
	progress={countdown.progress}
	background={prefs.theme.b}
	completed={prefs.theme.c}
	onclick={isExtension ? () => openLink(homeOrigin) : undefined}
/>
<main style:color={prefs.theme.t}>
	<Account />
	<Countdown />
	<SettingsButton {width} />
</main>

<Modal
	title="Notifications?"
	open={overlays.modal === 'notifications'}
	onclose={() => (overlays.modal = undefined)}
>
	<NotificationsPrompt />
</Modal>
<Toast open={overlays.toast === 'extension'} onclose={() => (overlays.toast = undefined)}>
	Install the <a target="_blank" href={extensionUrl}>Chrome Extension</a>
</Toast>

<style>
	main {
		position: absolute;
		width: 100%;
	}
</style>
