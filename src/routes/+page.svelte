<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { esMovil } from '$lib/features/platform';

	onMount(() => {
		void goto(resolve($esMovil ? '/m' : '/app'), { replaceState: true });
	});
</script>

<svelte:head>
	<title>Taxorium</title>
</svelte:head>
