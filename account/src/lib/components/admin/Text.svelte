<!-- Stored text, such as an error's stack: its lines, and its indents of four spaces, kept. -->
<script lang="ts">
	let { text }: { text: string | null } = $props();

	const lines = $derived(
		text
			? text
					// Newlines may be stored escaped.
					.replaceAll('\\n', '\n')
					.split('\n')
					.map((line) => line.replaceAll('    ', ' '.repeat(4)))
			: ['null'],
	);
</script>

<code>
	{#each lines as line, index (index)}{#if index > 0}<br />{/if}{line}{/each}
</code>
