<script lang="ts">
	import { onDestroy } from 'svelte';
	import { isAuthenticated } from '$lib/features/auth';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import { licenseValid } from '$lib/features/license';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';
	import MainControls from './main-controls/MainControls.svelte';
	import PanelNavegacion from './panels/ItemsNavegacion.svelte';
	import PanelRubros from './panels/PanelRubros.svelte';
	import {
		seccionesRegistros,
		type ElementoNavegacion,
		type SeccionNavegacion
	} from './navigation';
	import { IconDotsVertical } from '@tabler/icons-svelte';
	import { activePlugins } from '$lib/core/plugins';
	import { idVistaPlugin } from '$lib/core/plugins/ids';
	import { barraLateralDerecha } from '$lib/features/settings';

	type Seccion = 'registros' | 'rubros';

	let { onSeleccionarOpcion }: { onSeleccionarOpcion?: (opcion: ElementoNavegacion) => void } =
		$props();

	let anchoBarraLateral = $state(250);
	let estaRedimensionando = $state(false);

	// En una caja la sesión válida es la del vendedor; la cuenta del dueño y la
	// licencia solo aplican al nodo servidor.
	let esCaja = $derived($configStore.role === 'client');
	let haySesion = $derived(esCaja ? !!$sellerAuth : $isAuthenticated && $licenseValid);

	let seccionActiva: Seccion | null = $state(null);

	// Los rubros se obtienen dinámicamente desde el registro de plugins de Taxor (estilo VS Code)
	let seccionesRubrosDinamicas = $derived<SeccionNavegacion[]>([
		{
			titulo: 'Rubros',
			elementos: $activePlugins.flatMap((p) =>
				p.vistas.map((v) => ({
					nombre: idVistaPlugin(p.id, v.id),
					titulo: v.nombre,
					pluginId: p.id,
					icono: v.icono ?? p.icono,
					vista: v.vista,
					props: v.props,
					accesoRequerido: v.accesoRequerido
				}))
			)
		}
	]);

	let paneles = $derived<Record<Seccion, SeccionNavegacion[]>>({
		registros: seccionesRegistros,
		rubros: seccionesRubrosDinamicas
	});

	function cambiarSeccion(seccion: Seccion) {
		seccionActiva = seccionActiva === seccion ? null : seccion;
	}

	// Mantener el sidebar encogido mientras no haya una sesión iniciada
	$effect(() => {
		if (haySesion) {
			seccionActiva ??= 'registros';
		} else {
			seccionActiva = null;
		}
	});

	function redimensionar(e: MouseEvent) {
		if (!estaRedimensionando) return;

		let nuevoAncho = $barraLateralDerecha ? window.innerWidth - e.clientX : e.clientX;

		if (nuevoAncho < 100) {
			seccionActiva = null;
			anchoBarraLateral = 300;
			detenerRedimension();
			return;
		}

		anchoBarraLateral = Math.min(Math.max(nuevoAncho, 250), 360);
	}

	function detenerRedimension() {
		if (!estaRedimensionando) return;
		estaRedimensionando = false;

		document.removeEventListener('mousemove', redimensionar);
		document.removeEventListener('mouseup', detenerRedimension);
		document.body.style.cursor = '';
		document.body.style.userSelect = '';
	}

	function iniciarRedimension(e: MouseEvent) {
		e.preventDefault();
		estaRedimensionando = true;

		document.addEventListener('mousemove', redimensionar);
		document.addEventListener('mouseup', detenerRedimension);

		document.body.style.cursor = 'ew-resize';
		document.body.style.userSelect = 'none';
	}

	onDestroy(() => {
		detenerRedimension();
	});
</script>

<aside
	class="relative grid h-full grid-rows-[1fr_auto_auto] text-brand-text-primary select-none {$barraLateralDerecha
		? 'order-last border-l'
		: 'border-r'} border-brand-border {seccionActiva
		? $barraLateralDerecha
			? 'grid-cols-[1fr_auto]'
			: 'grid-cols-[auto_1fr]'
		: 'grid-cols-[auto]'}"
	style={seccionActiva ? `width: ${anchoBarraLateral}px;` : 'width: max-content;'}
>
	<!-- BARRA DE ACCIONES (FIJA) -->
	<MainControls
		class={$barraLateralDerecha ? 'order-last' : ''}
		{seccionActiva}
		onCambiarSeccion={cambiarSeccion}
		{onSeleccionarOpcion}
	/>

	<!-- PANEL DESPLEGABLE DINÁMICO -->
	{#if seccionActiva === 'rubros'}
		<Scroll
			class="row-span-3 h-full min-h-0 min-w-0 overflow-hidden"
			maxHeight="calc(100vh - 64px - 0px)"
			orientation="vertical"
		>
			<PanelRubros {onSeleccionarOpcion} />
		</Scroll>
	{:else if seccionActiva}
		<Scroll
			class="row-span-3 h-full min-h-0 min-w-0 overflow-hidden"
			maxHeight="calc(100vh - 64px - 0px)"
			orientation="vertical"
		>
			<PanelNavegacion secciones={paneles[seccionActiva]} {onSeleccionarOpcion} />
		</Scroll>
	{/if}

	{#if seccionActiva}
		<!-- CONTROL DE REDIMENSIONAMIENTO -->
		<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
		<div
			role="separator"
			aria-orientation="vertical"
			class="absolute top-0 {$barraLateralDerecha
				? '-left-1'
				: '-right-1'} z-9 flex h-full w-1 cursor-ew-resize flex-col items-center justify-center leading-none text-brand-text-secondary hover:bg-brand-bg-blue hover:opacity-100"
			class:bg-blue-500={estaRedimensionando}
			onmousedown={iniciarRedimension}
		>
			<IconDotsVertical size={14} />
		</div>
	{/if}
</aside>
