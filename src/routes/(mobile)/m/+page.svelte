<script lang="ts">
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import MobileConnect from '$lib/components/ui/mobile/MobileConnect.svelte';
	import MobileLogin from '$lib/components/ui/mobile/MobileLogin.svelte';
	import MobileApp from '$lib/components/ui/mobile/MobileApp.svelte';
</script>

<svelte:head>
	<title>Taxorium Caja</title>
</svelte:head>

<div class="flex h-full min-h-0 flex-col">
	{#if $configStore.role !== 'client'}
		<MobileConnect />
	{:else if !$sellerAuth}
		<MobileLogin />
	{:else}
		<MobileApp />
	{/if}
</div>
