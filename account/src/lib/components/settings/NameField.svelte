<!-- A period's name. -->
<script lang="ts">
	import { isFreePeriod, type Settings } from '../../settings.svelte.ts';

	let { settings, period }: { settings: Settings; period: string } = $props();

	const id = $props.id();
	const name = $derived(settings.names[period] ?? '');
</script>

<div class="material-input-group">
	<input
		{id}
		maxlength="20"
		autocomplete="off"
		class="material-input"
		class:has-value={name !== ''}
		bind:value={
			() => name,
			(value) => {
				settings.names[period] = value;
			}
		}
	/>
	<label for={id}>{period} {isFreePeriod(name) ? '- removed from schedule' : ''}</label>
</div>
