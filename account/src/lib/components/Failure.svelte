<!-- What went wrong, when the site can't go on. -->
<script lang="ts">
	import type { Reason } from '../failure.svelte.ts';
	import { signInUrl } from '../google.ts';
	import Notice from './Notice.svelte';

	let { reason }: { reason: Reason } = $props();
</script>

{#if reason === 'sign-in'}
	<Notice heading="We couldn't sign you in.">
		Please <a href={signInUrl} rel="external">try again</a>.
	</Notice>
{:else}
	<Notice heading="Something went wrong.">Please try again in a few minutes.</Notice>
{/if}
