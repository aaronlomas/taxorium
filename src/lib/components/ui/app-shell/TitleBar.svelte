<script lang="ts">
	import { IconMinus, IconArrowBadgeUp, IconX, IconArrowBadgeDown } from '@tabler/icons-svelte';
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import IconoTx from '$lib/components/core/primitives/icon/IconoTx.svelte';
	import { isMaximized, refreshWindowState } from '$lib/features/window';
	import { isAuthenticated } from '$lib/features/auth';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { templateEditor } from '$lib/features/print';
	import { info } from '$lib/features/info';
	import AboutModal from '$lib/components/ui/features/info/AboutModal.svelte';
	import { showRubrosSection, toggleShowRubrosSection } from '$lib/features/navigation';
	import MenuBar, {
		type MenuBarEntry,
		type MenuBarItem
	} from '$lib/components/core/primitives/navigation/menu-bar/MenuBar.svelte';

	const ventanaApp = getCurrentWindow();

	// El menú superior solo existe cuando hay una sesión iniciada (dueño o vendedor).
	let haySesion = $derived($isAuthenticated || !!$sellerAuth);

	$effect(() => {
		void info.init();
	});

	const {
		editTemplateEnabled,
		showLogoSettings,
		showHeaderSettings,
		showFringeSettings,
		showSalesDataSettings,
		showSalesDetailsSettings,
		showTotalsSettings,
		showFooterSettings,
		toggleEditTemplate,
		toggleLogoSettings,
		toggleHeaderSettings,
		toggleFringeSettings,
		toggleSalesDataSettings,
		toggleSalesDetailsSettings,
		toggleTotalsSettings,
		toggleFooterSettings,
		setEditTemplate
	} = templateEditor;

	$effect(() => {
		if (!$isAuthenticated) {
			setEditTemplate(false);
		}
	});

	const menuEntries = $derived.by<MenuBarEntry[]>(() => {
		const vistaItems: MenuBarItem[] = [];

		if ($isAuthenticated) {
			vistaItems.push({
				label: 'Editar Plantilla',
				checked: $editTemplateEnabled,
				onclick: toggleEditTemplate,
				items: $editTemplateEnabled
					? [
							{
								label: 'Logo',
								checked: $showLogoSettings,
								onclick: toggleLogoSettings
							},
							{
								label: 'Encabezado',
								checked: $showHeaderSettings,
								onclick: toggleHeaderSettings
							},
							{
								label: 'Franja',
								checked: $showFringeSettings,
								onclick: toggleFringeSettings
							},
							{
								label: 'Datos de Venta',
								checked: $showSalesDataSettings,
								onclick: toggleSalesDataSettings
							},
							{
								label: 'Detalle de Venta',
								checked: $showSalesDetailsSettings,
								onclick: toggleSalesDetailsSettings
							},
							{
								label: 'Totales',
								checked: $showTotalsSettings,
								onclick: toggleTotalsSettings
							},
							{
								label: 'Pie de página',
								checked: $showFooterSettings,
								onclick: toggleFooterSettings
							}
						]
					: undefined
			});
		}

		vistaItems.push({
			label: 'Mostrar Categorías',
			checked: $showRubrosSection,
			onclick: toggleShowRubrosSection
		});

		return [
			{
				label: 'Archivo',
				items: [
					{
						label: 'Generar Copia de Seguridad',
						onclick: () => {}
					},
					{
						label: 'Importar Copia de Seguridad',
						onclick: () => {}
					}
				]
			},
			{
				label: 'Vista',
				items: vistaItems
			},
			{
				label: 'Ayuda',
				items: [
					{
						label: 'Acerca de Taxorium',
						onclick: () => info.abrirAcercaDe()
					}
				]
			}
		];
	});

	async function minimizar() {
		try {
			await ventanaApp.minimize();
		} catch (e) {
			console.error(e);
		}
	}

	async function alternarMaximizar() {
		try {
			await ventanaApp.toggleMaximize();
			await refreshWindowState();
		} catch (e) {
			console.error(e);
		}
	}

	async function cerrar() {
		try {
			await ventanaApp.close();
		} catch (e) {
			console.error(e);
		}
	}
</script>

<div
	class="flex h-8 shrink-0 items-center border-b border-brand-border bg-brand-bg-primary select-none"
>
	<div data-tauri-drag-region class="flex h-full items-center gap-2 px-3">
		<IconoTx size={16} class="pointer-events-none" />
	</div>
	{#if haySesion}
		<div class="h-5 rounded">
			<MenuBar entries={menuEntries} class="rounded" />
		</div>
	{/if}
	<!-- REGIÓN DE ARRASTRE -->
	<div data-tauri-drag-region class="h-full flex-1"></div>

	<!-- CONTROLES DE VENTANA -->
	<div class="flex h-full">
		<button
			class="flex h-full cursor-default items-center justify-center px-3.5 text-brand-text-secondary transition-colors hover:bg-brand-bg-secondary hover:text-brand-text-hover"
			onclick={minimizar}
			aria-label="Minimizar"
			type="button"
			tabindex="-1"
		>
			<IconMinus size={16} stroke={1.5} />
		</button>
		<button
			class="flex h-full cursor-default items-center justify-center px-3.5 text-brand-text-secondary transition-colors hover:bg-brand-bg-secondary hover:text-brand-text-hover"
			onclick={alternarMaximizar}
			aria-label={$isMaximized ? 'Restaurar' : 'Maximizar'}
			type="button"
			tabindex="-1"
		>
			{#if $isMaximized}
				<IconArrowBadgeDown size={20} stroke={1.5} />
			{:else}
				<IconArrowBadgeUp size={20} stroke={1.5} />
			{/if}
		</button>
		<button
			class="group flex h-full cursor-default items-center justify-center px-4 text-brand-text-secondary transition-colors hover:bg-red-500 hover:text-brand-text-hover"
			onclick={cerrar}
			aria-label="Cerrar"
			type="button"
			tabindex="-1"
		>
			<IconX
				size={16}
				stroke={1.5}
				class="text-brand-text-secondary transition-colors group-hover:text-brand-text-hover"
			/>
		</button>
	</div>
</div>

<AboutModal isOpen={info.aboutOpen} onClose={() => info.cerrarAcercaDe()} />
