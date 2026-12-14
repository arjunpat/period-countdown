<!-- Saves the settings, as does Ctrl+S (⌘S on a Mac) while it is shown. -->
<script lang="ts">
	import type { Attachment } from 'svelte/attachments';
	import { invalidLinks, type SaveResult, type Settings } from '../../settings.svelte.ts';

	let { settings, onInvalidLinks }: { settings: Settings; onInvalidLinks: () => void } = $props();

	const mac = /Mac/.test(navigator.platform);

	/** Whether the button is off: as it saves, and for a moment after. */
	let saving = $state(false);
	let result = $state<SaveResult>();

	const problem = $derived.by(() => {
		if (result === 'failed') return "Couldn't save your settings. Please try again.";
		if (result === 'invalid-links' && invalidLinks(settings.links, settings.periods).length > 0) {
			return 'Some meeting links are invalid. Fix them to save your settings.';
		}
		return undefined;
	});

	/** The message is below the button, which can be at the bottom of the window. */
	const reveal: Attachment<HTMLElement> = (message) => {
		message.scrollIntoView({ block: 'nearest' });
	};

	async function save(): Promise<void> {
		if (saving) return;
		saving = true;
		result = undefined;
		result = await settings.save();
		if (result === 'saved') {
			setTimeout(() => {
				saving = false;
			}, 2000);
		} else {
			saving = false;
			if (result === 'invalid-links') onInvalidLinks();
		}
	}

	function onkeydown(event: KeyboardEvent): void {
		// keyCode is the S key on any keyboard layout, as for the browser's own shortcuts.
		// eslint-disable-next-line @typescript-eslint/no-deprecated
		if (event.keyCode === 83 && (mac ? event.metaKey : event.ctrlKey)) {
			event.preventDefault();
			void save();
		}
	}
</script>

<svelte:document {onkeydown} />

<button class="material-form-button" onclick={save} disabled={saving}>Save All Settings</button>
{#if problem}
	<p {@attach reveal}>{problem}</p>
{/if}

<style>
	p {
		margin-top: 10px;
		text-align: center;
		font-size: 14px;
		color: red;
	}
</style>
