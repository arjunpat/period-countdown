<!-- The tab for naming classes. -->
<script lang="ts">
	import type { Settings } from '../../settings.svelte.ts';
	import ClassList from './ClassList.svelte';
	import NameField from './NameField.svelte';

	let { settings }: { settings: Settings } = $props();
</script>

<div>
	<div class="space"></div>
	<ClassList {settings}>
		{#snippet field(period)}
			<NameField {settings} {period} />
		{/snippet}
	</ClassList>
</div>

<style>
	.space {
		height: 57px;
	}

	@media only screen and (max-width: 500px) {
		.space {
			height: 35px;
		}
	}
</style>
