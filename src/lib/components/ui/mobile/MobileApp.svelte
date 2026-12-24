<script lang="ts">
	import { onMount, type ComponentType } from 'svelte';
	import {
		IconFileInvoice,
		IconLogout,
		IconMessageCircle,
		IconPackages,
		IconShoppingCart,
		IconUserCircle
	} from '@tabler/icons-svelte';
	import { Button, Hint } from '$lib/components/core/primitives';
	import { chatStore } from '$lib/components/ui/features/chat/store';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { permiteAcceso } from '$lib/features/sellers';
	import MobileAccount from './MobileAccount.svelte';
	import MobileChat from './MobileChat.svelte';
	import MobileDrafts from './MobileDrafts.svelte';
	import MobileProducts from './MobileProducts.svelte';
	import MobileSales from './MobileSales.svelte';

	type TabId = 'ventas' | 'cotizaciones' | 'productos' | 'chat' | 'cuenta';

	interface TabMovil {
		id: TabId;
		label: string;
		icono: ComponentType;
	}

	let tabPreferida = $state<TabId>('ventas');

	onMount(() => {
		void sellerAuth.refresh();
	});

	const tabsPermitidas = $derived.by(() => {
		const accesos = $sellerAuth?.accesos;
		const tabs: TabMovil[] = [];

		if (permiteAcceso(accesos, 'sales')) {
			tabs.push({ id: 'ventas', label: 'Ventas', icono: IconShoppingCart });
			tabs.push({ id: 'cotizaciones', label: 'Cotizaciones', icono: IconFileInvoice });
		}

		if (permiteAcceso(accesos, 'products')) {
			tabs.push({ id: 'productos', label: 'Productos', icono: IconPackages });
		}

		tabs.push({ id: 'chat', label: 'Chat', icono: IconMessageCircle });
		tabs.push({ id: 'cuenta', label: 'Cuenta', icono: IconUserCircle });
		return tabs;
	});

	const tabActiva = $derived(
		tabsPermitidas.some((tab) => tab.id === tabPreferida)
			? tabPreferida
			: (tabsPermitidas[0]?.id ?? 'cuenta')
	);

	const nombreVendedor = $derived($sellerAuth?.nombres || $sellerAuth?.usuario || 'Vendedor');
	const hayChatPendiente = $derived($chatStore.noLeidos > 0);
</script>

<div class="flex h-full min-h-0 flex-col bg-brand-bg-primary">
	<header class="flex shrink-0 items-center gap-2 border-b border-brand-border px-3 py-2">
		<div class="flex min-w-0 flex-1 items-center gap-2">
			<span class="shrink-0 text-sm font-bold text-brand-text-sky">Usuario:</span>
			{#if $sellerAuth}
				<span class="min-w-0 truncate text-xs text-brand-text-secondary">
					{nombreVendedor}{#if $sellerAuth.dominio}
						· {$sellerAuth.dominio}{/if}
				</span>
			{/if}
		</div>

		<Hint text="Cerrar sesión" side="bottom" align="end">
			<Button
				variant="outline"
				size="sm"
				aria-label="Cerrar sesión"
				onclick={() => sellerAuth.logout()}
			>
				<IconLogout size={16} />
			</Button>
		</Hint>
	</header>

	<main class="min-h-0 flex-1 overflow-hidden">
		{#if tabActiva === 'ventas'}
			<MobileSales />
		{:else if tabActiva === 'cotizaciones'}
			<MobileDrafts />
		{:else if tabActiva === 'productos'}
			<MobileProducts />
		{:else if tabActiva === 'chat'}
			<MobileChat />
		{:else}
			<MobileAccount />
		{/if}
	</main>

	<nav class="flex shrink-0 border-t border-brand-border bg-brand-bg-primary">
		{#each tabsPermitidas as tab (tab.id)}
			{@const Icono = tab.icono}
			{@const chatPendiente = tab.id === 'chat' && hayChatPendiente}
			<button
				type="button"
				class="flex flex-1 flex-col items-center justify-center gap-0.5 py-2 text-[11px] font-medium {chatPendiente
					? 'font-semibold text-brand-text-warning'
					: tabActiva === tab.id
						? 'text-brand-text-sky'
						: 'text-brand-text-secondary'}"
				aria-current={tabActiva === tab.id ? 'page' : undefined}
				aria-label={chatPendiente ? `${tab.label}, mensajes sin leer` : tab.label}
				onclick={() => (tabPreferida = tab.id)}
			>
				<Icono size={22} />
				<span>{tab.label}</span>
			</button>
		{/each}
	</nav>
</div>
