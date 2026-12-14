<!-- How long something took across page views, in ms. -->
<script lang="ts">
	import { round, type Timing } from '../../admin/api.ts';

	let { name, timing }: { name: string; timing: Timing } = $props();
</script>

<div>
	<h2>{name}</h2>
	<br />
	<h3>Max: {timing.max}</h3>
	<h3>Min: {timing.min}</h3>
	<h3>Avg: {round(timing.avg)}</h3>
	<h3>STD: {round(timing.std)}</h3>
</div>

<style>
	h2 {
		font-weight: bold;
	}
</style>
