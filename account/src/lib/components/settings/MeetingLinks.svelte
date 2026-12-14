<!-- The tab for classes' meeting links. -->
<script lang="ts">
	import type { Settings } from '../../settings.svelte.ts';
	import ClassList from './ClassList.svelte';
	import LinkField from './LinkField.svelte';

	let { settings }: { settings: Settings } = $props();
</script>

<div>
	<br />
	<div class="intro">
		<p>Does your class use the <span class="same">same (recurring) meeting link</span>?</p>
		<p>Paste the link here, and it will be easily accessible from periods.io.</p>
	</div>
	<br /><br />
	<ClassList {settings}>
		{#snippet field(period)}
			<LinkField {settings} {period} />
		{/snippet}
	</ClassList>
</div>

<style>
	.intro {
		margin-left: 20px;
	}

	.same {
		font-weight: bold;
	}
</style>
