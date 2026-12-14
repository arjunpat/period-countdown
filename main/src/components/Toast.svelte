<!-- A message that slides up from the bottom-left corner. -->
<script lang="ts">
	import type { Snippet } from 'svelte';
	import { pressable } from '../lib/pressable';

	let { open, onclose, children }: { open: boolean; onclose: () => void; children: Snippet } =
		$props();
</script>

<div class="toast" class:open role="status">
	<p>
		<span class="message">{@render children()}</span>
		<span class="close" {@attach pressable(onclose)}>Close</span>
	</p>
</div>

<style>
	.toast {
		position: fixed;
		bottom: -200px;
		left: 15px;
		z-index: 55;
		display: table;
		width: 300px;
		height: 35px;
		margin: 10px;
		padding: 20px;
		border-radius: 4px;
		background-color: #323232;
		box-shadow: 5px 4px 11px 2px rgba(0, 0, 0, 0.28);
		transition: bottom 0.3s ease;
	}

	.open {
		bottom: 15px;
	}

	p {
		display: table-cell;
		vertical-align: middle;
		font-size: 16px;
		color: #f1f1f1;
	}

	.message {
		display: inline-block;
		padding: 6px 0;
	}

	.close {
		float: right;
		padding: 6px;
		color: #2693e6;
		text-transform: uppercase;
		cursor: pointer;
		user-select: none;
		transition: 150ms ease all;
	}

	.close:hover {
		background: #444444;
		border-radius: 6px;
		color: #3e9ee6;
	}

	.close:active {
		background: #5a5a5a;
	}

	@media (max-width: 375px) {
		.toast {
			width: 225px;
		}

		p {
			font-size: 12px;
		}
	}
</style>
