<script lang="ts">
	import Tab, { type TabItem } from '$lib/components/core/primitives/data/Tab.svelte';
	import SttsCompanyView from './SttsCompanyView.svelte';
	import SttsTaxoriumView from './SttsTaxoriumView.svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';

	type Seccion = 'negocio' | 'sistema';

	const SECCIONES: readonly TabItem[] = [
		{ label: 'Configuración de negocio', value: 'negocio' },
		{ label: 'Configuración del sistema', value: 'sistema' }
	];

	let seccionActiva = $state<Seccion>('negocio');
</script>

<Scroll orientation="vertical" class="min-h-0 flex-1">
	<div class="flex flex-col gap-2 text-brand-text-secondary pr-4 bg-brand-bg-primary py-2">
		<div class="w-140 m-auto">
			<Tab
				items={SECCIONES}
				value={seccionActiva}
				onChange={(value) => (seccionActiva = value as Seccion)}
				size="md"
			/>
		</div>

		{#if seccionActiva === 'negocio'}
			<SttsCompanyView />
		{:else}
			<SttsTaxoriumView />
		{/if}
	</div>
</Scroll>
