<!-- How the countdown looks in a theme. -->
<script lang="ts">
	import type { Theme } from '../../api.ts';

	let { theme }: { theme: Theme | undefined } = $props();

	const color = $derived(theme?.t ?? '#000');
</script>

<div class="preview" style:background={theme?.b ?? 'transparent'}>
	<span class="period" style:color>Schedule A ▸ Period 1</span>
	<span class="time" style:color>1:12:53</span>
</div>

<style>
	.preview {
		border-radius: 8px;
		height: 275px;
		box-shadow:
			0 2px 2px 0 rgba(0, 0, 0, 0.14),
			0 3px 1px -2px rgba(0, 0, 0, 0.12),
			0 1px 5px 0 rgba(0, 0, 0, 0.2);
		transition: all 0.2s ease;
		position: relative;
		user-select: none;
		max-width: 550px;
		margin: 0 auto;
	}

	span {
		position: absolute;
	}

	.period {
		bottom: 94px;
		left: 20px;
		font-size: 20px;
		font-family: 'Product Sans';
	}

	.time {
		bottom: 4px;
		left: 14px;
		font-size: 80px;
	}
</style>
