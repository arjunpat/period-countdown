<!-- A big orange box across the page, with a heading and a line below it. -->
<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		heading,
		width = '90%',
		children,
	}: { heading: string; width?: string; children: Snippet } = $props();
</script>

<div class="notice">
	<div class="box" style:width>
		<span class="heading">{heading}</span><br />
		<span class="line">{@render children()}</span>
	</div>
</div>

<style>
	.notice {
		display: flex;
		justify-content: center;
		align-items: center;
		height: 100%;
		width: 100%;
	}

	.box {
		background: #f17600;
		padding: 40px 40px;
		border-radius: 12px;
	}

	.heading {
		font-size: 100px;
		color: #fff;
		font-weight: bold;
	}

	.line {
		padding-left: 10px;
		font-size: 50px;
		color: #fff;
	}
</style>
