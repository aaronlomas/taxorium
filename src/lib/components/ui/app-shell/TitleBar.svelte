<script lang="ts">
	import { onMount } from 'svelte';
	import { IconMinus, IconArrowBadgeUp, IconX, IconArrowBadgeDown } from '@tabler/icons-svelte';
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import { confirm as tauriConfirm, message as tauriMessage } from '@tauri-apps/plugin-dialog';
	import IconoTx from '$lib/components/core/primitives/icon/IconoTx.svelte';
	import { isMaximized, refreshWindowState } from '$lib/features/window';
	import { isAuthenticated, currentUser } from '$lib/features/auth';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { templateEditor } from '$lib/features/print';
	import { info } from '$lib/features/info';
	import AboutModal from '$lib/components/ui/features/info/AboutModal.svelte';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import SttsSupport from '$lib/components/ui/features/settings/SttsSupport.svelte';
	import { showRubrosSection, toggleShowRubrosSection } from '$lib/features/navigation';
	import { barraLateralVisible } from '$lib/features/settings';
	import MenuBar, {
		type MenuBarEntry,
		type MenuBarItem
	} from '$lib/components/core/primitives/navigation/menu-bar/MenuBar.svelte';
	import { exportarCopiaSeguridad, importarCopiaSeguridad } from '$lib/features/backup';
	import { taxorNotify } from '$lib/core/notify';
	import BackupPassphraseModal from '$lib/components/ui/features/backup/BackupPassphraseModal.svelte';

	const ventanaApp = getCurrentWindow();

	// El menú superior solo existe cuando hay una sesión iniciada (dueño o vendedor).
	let haySesion = $derived($isAuthenticated || !!$sellerAuth);
	let esDueno = $derived($isAuthenticated && !!$currentUser?.id);
	let backupBusy = $state(false);
	let backupModalOpen = $state(false);
	let backupMode = $state<'export' | 'import'>('export');
	let supportOpen = $state(false);

	onMount(() => {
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
			label: 'Mostrar Barra Lateral',
			checked: $barraLateralVisible,
			onclick: () => barraLateralVisible.alternar()
		});

		vistaItems.push({
			label: $sellerAuth ? 'Mostrar Extensiones' : 'Mostrar Categorías',
			checked: $showRubrosSection,
			onclick: toggleShowRubrosSection
		});

		const entries: MenuBarEntry[] = [];

		if (haySesion) {
			const archivoItems: MenuBarItem[] = [];
			if (esDueno) {
				archivoItems.push(
					{
						label: 'Generar Copia de Seguridad',
						disabled: backupBusy,
						onclick: () => void generarCopiaSeguridad()
					},
					{
						label: 'Importar Copia de Seguridad',
						disabled: backupBusy,
						onclick: () => void importarCopia()
					}
				);
			}
			if (archivoItems.length > 0) {
				archivoItems.push({ type: 'divider' });
			}
			archivoItems.push({
				label: 'Soporte y Diagnóstico',
				onclick: () => (supportOpen = true)
			});
			entries.push({
				label: 'Archivo',
				items: archivoItems
			});
		}

		entries.push(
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
		);

		return entries;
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

	async function generarCopiaSeguridad() {
		if (backupBusy) return;
		const owner = $currentUser;
		if (!$isAuthenticated || !owner?.id) {
			taxorNotify.error(
				'Solo el propietario autenticado puede generar copias de seguridad.',
				'Acceso restringido'
			);
			return;
		}
		backupMode = 'export';
		backupModalOpen = true;
	}

	async function importarCopia() {
		if (backupBusy) return;
		const owner = $currentUser;
		if (!$isAuthenticated || !owner?.id) {
			taxorNotify.error(
				'Solo el propietario autenticado puede importar copias de seguridad.',
				'Acceso restringido'
			);
			return;
		}

		const confirmado = await tauriConfirm(
			'Importar una copia de seguridad reemplazará los datos locales actuales (comprobantes, clientes, productos, caja y configuración). ¿Deseas continuar?',
			{
				title: 'Importar copia de seguridad',
				kind: 'warning',
				okLabel: 'Sí, importar',
				cancelLabel: 'Cancelar'
			}
		);
		if (!confirmado) return;

		backupMode = 'import';
		backupModalOpen = true;
	}

	async function ejecutarBackupConFrase(passphrase: string) {
		const owner = $currentUser;
		if (!$isAuthenticated || !owner?.id) {
			throw new Error('Solo el propietario autenticado puede gestionar copias de seguridad.');
		}

		backupBusy = true;
		try {
			if (backupMode === 'export') {
				const ruta = await exportarCopiaSeguridad(owner.id, owner.email ?? null, passphrase);
				taxorNotify.success(`Copia guardada en: ${ruta}`, 'Copia de seguridad');
			} else {
				const ruta = await importarCopiaSeguridad(owner.id, passphrase);
				await tauriMessage(
					`Copia de seguridad restaurada desde:\n${ruta}\n\nLa aplicación se recargará para mostrar los datos restaurados.`,
					{
						title: 'Copia de seguridad restaurada',
						kind: 'info'
					}
				);
				window.location.reload();
			}
		} catch (e) {
			if (String(e) !== 'Cancelado') {
				taxorNotify.error(
					String(e),
					backupMode === 'export' ? 'Error al generar copia' : 'Error al importar copia'
				);
			}
			throw e;
		} finally {
			backupBusy = false;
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
<Modal
	bind:isOpen={supportOpen}
	onClose={() => (supportOpen = false)}
	title="Soporte y diagnóstico"
>
	<SttsSupport />
</Modal>
{#if backupModalOpen}
	<BackupPassphraseModal
		bind:isOpen={backupModalOpen}
		onClose={() => (backupModalOpen = false)}
		mode={backupMode}
		onSubmit={ejecutarBackupConFrase}
	/>
{/if}
