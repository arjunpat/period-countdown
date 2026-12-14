<!-- The dialog's text that offers notifications five minutes before the end of each period. -->
<script lang="ts">
	import { api } from '../lib/api';
	import { pressable } from '../lib/pressable';

	async function enable() {
		if ((await Notification.requestPermission()) !== 'granted') return;
		api.notificationsOn().catch(() => {
			// Only analytics.
		});
	}
</script>

We can <strong>notify you when 5 minutes</strong> are left of a period!<br /><br />To enable
notifications,
<!-- A link in looks, a button in function: `pressable` gives it the role. -->
<!-- svelte-ignore a11y_missing_attribute -->
<a {@attach pressable(() => void enable())}>click here.</a><br /><br />Note: you'll only receive
these notifications when you have a tab of periods.io open.

<style>
	strong {
		font-weight: bold;
	}
</style>
