<!-- The most common values of a column, and how often each comes up. -->
<script lang="ts">
	import { percent, type Popular } from '../../admin/api.ts';

	let { title, data, total }: { title: string; data: Popular<string | number>[]; total: number } =
		$props();
</script>

<div class="list">
	<h2>{title}</h2>
	<br />
	{#each data as { value, count }, index (index)}
		<div>
			<span>{value ?? 'null'}</span>
			<span class="count">{count} <span class="share">({percent(count, total)})</span></span>
		</div>
	{/each}
</div>

<style>
	.list {
		width: 300px;
		margin: 15px;
	}

	h2 {
		font-size: 35px;
		font-weight: bold;
	}

	.list > div {
		padding: 4px;
		border-bottom: 1px solid #ccc;
	}

	.count {
		float: right;
	}

	.share {
		color: #444;
	}
</style>
