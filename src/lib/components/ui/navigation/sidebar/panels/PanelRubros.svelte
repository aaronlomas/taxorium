<script lang="ts">
	import { Search, Badge, Switch } from '$lib/components/core/primitives';
	import {
		IconPuzzle,
		IconChevronRight,
		IconChevronDown,
		IconCheck,
		IconInfoCircle,
		IconFolder,
		IconWorld
	} from '@tabler/icons-svelte';
	import {
		pluginCatalog,
		fuentePlugins,
		sincronizandoCatalogo,
		errorCatalogo,
		type CatalogPlugin
	} from '$lib/core/plugins/catalog';
	import { activePlugins } from '$lib/core/plugins';
	import { idDetallePlugin, idVistaPlugin } from '$lib/core/plugins/ids';
	import { claveAccesoExtension } from '$lib/core/plugins/access';
	import type { PluginView, TaxorPlugin } from '$lib/core/plugins/types';
	import { activeOption } from '$lib/features/navigation';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import { permiteAcceso } from '$lib/features/sellers';
	import type { ElementoNavegacion } from '../navigation';
	import PluginDetailView from '$lib/components/ui/features/plugins/PluginDetailView.svelte';

	interface Props {
		onSeleccionarOpcion?: (opcion: ElementoNavegacion) => void;
	}

	let { onSeleccionarOpcion }: Props = $props();

	let busqueda = $state('');
	let seccionInstaladosAbierta = $state(true);
	let seccionDisponiblesAbierta = $state(true);
	let esRemoto = $derived($fuentePlugins === 'remoto');
	let esVendedor = $derived(Boolean($sellerAuth));
	let extensionesVendedor = $derived.by(() => {
		if (!esVendedor) return [];
		const accesos = $sellerAuth?.accesos;
		return $activePlugins
			.map((plugin) => ({
				plugin,
				vistas: plugin.vistas.filter((vista) =>
					permiteAcceso(accesos, vista.accesoRequerido ?? claveAccesoExtension(plugin.id))
				)
			}))
			.filter((item) => item.vistas.length > 0);
	});

	function coincideBusqueda(p: CatalogPlugin, q: string): boolean {
		if (!q) return true;
		return (
			p.nombre.toLowerCase().includes(q) ||
			p.rubro.toLowerCase().includes(q) ||
			p.category.toLowerCase().includes(q) ||
			p.descripcion.toLowerCase().includes(q) ||
			p.id.toLowerCase().includes(q) ||
			p.autor.toLowerCase().includes(q)
		);
	}

	// Extensiones instaladas coincidentes con la búsqueda
	let pluginsInstalados = $derived<CatalogPlugin[]>(
		$pluginCatalog.filter((p) => p.instalado && coincideBusqueda(p, busqueda.toLowerCase().trim()))
	);

	// Extensiones disponibles para instalar (no instaladas) coincidentes con la búsqueda
	let pluginsDisponibles = $derived<CatalogPlugin[]>(
		$pluginCatalog.filter((p) => !p.instalado && coincideBusqueda(p, busqueda.toLowerCase().trim()))
	);

	function abrirDetallePlugin(plugin: CatalogPlugin) {
		const opcion: ElementoNavegacion = {
			nombre: idDetallePlugin(plugin.id),
			titulo: `Extension: ${plugin.nombre}`,
			pluginId: plugin.id,
			icono: plugin.icono,
			vista: PluginDetailView,
			props: { pluginId: plugin.id }
		};

		activeOption.set(opcion);
		onSeleccionarOpcion?.(opcion);
	}

	/**
	 * La selección se conserva al abrir la vista de la extensión o al cambiar
	 * de pestaña porque se identifica por pluginId y no por un texto visible
	 * que puede repetirse entre extensiones.
	 */
	function esPluginSeleccionado(plugin: CatalogPlugin): boolean {
		const opcion = $activeOption;
		if (!opcion) return false;
		return opcion.pluginId === plugin.id || opcion.nombre === idDetallePlugin(plugin.id);
	}

	function abrirVista(pluginActivo: TaxorPlugin, vista: PluginView) {
		const opcion: ElementoNavegacion = {
			nombre: idVistaPlugin(pluginActivo.id, vista.id),
			titulo: vista.nombre,
			pluginId: pluginActivo.id,
			icono: vista.icono ?? pluginActivo.icono,
			vista: vista.vista,
			props: vista.props,
			accesoRequerido: vista.accesoRequerido
		};
		activeOption.set(opcion);
		onSeleccionarOpcion?.(opcion);
	}
</script>

{#if esVendedor}
	<div
		class="flex h-full min-h-0 w-full min-w-0 flex-col overflow-hidden text-brand-text-primary select-none"
	>
		<div class="shrink-0 border-b border-brand-border p-2">
			<div class="flex items-center justify-between px-1">
				<span class="text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
					Extensiones
				</span>
			</div>
		</div>
		<div class="min-h-0 min-w-0 flex-1 space-y-2 overflow-x-hidden overflow-y-auto p-2">
			{#if extensionesVendedor.length === 0}
				<p class="p-2 text-center text-xs text-brand-text-secondary">
					No tienes extensiones asignadas.
				</p>
			{:else}
				{#each extensionesVendedor as item (item.plugin.id)}
					<div class="space-y-1 rounded border border-brand-border bg-brand-bg-primary p-2">
						<div class="flex items-center gap-2 text-xs font-semibold text-brand-text-primary">
							{#if item.plugin.icono}
								<item.plugin.icono class="size-4 shrink-0" />
							{:else}
								<IconPuzzle class="size-4 shrink-0" />
							{/if}
							<span class="truncate">{item.plugin.nombre}</span>
						</div>
						{#each item.vistas as vista (vista.id)}
							{@const idVista = idVistaPlugin(item.plugin.id, vista.id)}
							{@const esActiva = $activeOption?.nombre === idVista}
							<button
								type="button"
								onclick={() => abrirVista(item.plugin, vista)}
								class="flex w-full cursor-pointer items-center justify-between rounded bg-brand-bg-secondary px-2 py-1 text-left text-xs transition-colors {esActiva
									? 'bg-brand-bg-secondary font-medium text-brand-text-sky'
									: 'text-brand-text-secondary hover:text-brand-text-primary'}"
							>
								<span class="truncate font-bold">{esActiva ? 'Abierto' : 'Abrir'}</span>
								<IconChevronRight class="size-3 text-brand-text-secondary" />
							</button>
						{/each}
					</div>
				{/each}
			{/if}
		</div>
	</div>
{:else}
	<div
		class="flex h-full min-h-0 w-full min-w-0 flex-col overflow-hidden text-brand-text-primary select-none"
	>
		<!-- ENCABEZADO Y BARRA DE BÚSQUEDA PRIMITIVA -->
		<div class="shrink-0 space-y-2 border-b border-brand-border p-2">
			<div class="flex items-center justify-between px-1">
				<span class="text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
					Categorías
				</span>
			</div>

			<!-- Primitiva Search del sistema -->
			<Search bind:value={busqueda} placeholder="Buscar Extensiones..." />
		</div>

		<!-- CONTENEDOR DE SECCIONES DESPLEGABLES ESTILO VS CODE -->
		<div class="min-h-0 min-w-0 flex-1 overflow-x-hidden overflow-y-auto">
			<!-- ============================================================ -->
			<!-- SECCIÓN DESPLEGABLE: INSTALADOS                              -->
			<!-- ============================================================ -->
			<div class="border-b border-brand-border">
				<!-- Header acordeón de sección -->
				<button
					type="button"
					onclick={() => (seccionInstaladosAbierta = !seccionInstaladosAbierta)}
					class="flex w-full cursor-pointer items-center justify-between bg-brand-bg-primary/50 px-2 py-1.5 text-left text-[11px] font-bold tracking-wider text-brand-text-secondary uppercase transition-colors hover:bg-brand-bg-secondary hover:text-brand-text-primary"
				>
					<div class="flex items-center gap-1.5 truncate">
						{#if seccionInstaladosAbierta}
							<IconChevronDown class="size-3.5 shrink-0 text-brand-text-secondary" />
						{:else}
							<IconChevronRight class="size-3.5 shrink-0 text-brand-text-secondary" />
						{/if}
						<span class="truncate">Instalados</span>
					</div>
					<span
						class="py-0.2 rounded-full bg-brand-bg-secondary px-1.5 font-mono text-[10px] text-brand-text-secondary"
					>
						{pluginsInstalados.length}
					</span>
				</button>

				<!-- Contenido desplegable -->
				{#if seccionInstaladosAbierta}
					<div class="space-y-1">
						{#if pluginsInstalados.length === 0}
							<div class="p-3 text-center">
								<p class="text-xs text-brand-text-secondary">
									{#if busqueda.trim()}
										Ninguna extensión instalada coincide con "{busqueda}".
									{:else}
										No hay extensiones instaladas.
									{/if}
								</p>
							</div>
						{:else}
							{#each pluginsInstalados as plugin (plugin.id)}
								{@const pluginActivo = $activePlugins.find((p) => p.id === plugin.id)}
								<div
									class="grid gap-1 bg-linear-to-br from-olive-500 from-30% via-olive-700 to-amber-500 to-90% bg-size-[160%_160%] bg-center p-2 transition-[background-position] duration-300 ease-in-out hover:bg-bottom-right"
								>
									<div class="flex items-center justify-between gap-1">
										<button
											type="button"
											class="flex min-w-0 flex-1 items-center gap-2 truncate text-left"
											onclick={() => abrirDetallePlugin(plugin)}
										>
											{#if plugin.icono}
												<plugin.icono class="size-4 shrink-0" />
											{:else}
												<IconPuzzle class="size-4 shrink-0" />
											{/if}
											<div class="min-w-0 flex-1 truncate">
												<span class="truncate text-xs font-semibold text-brand-text-white">
													{plugin.nombre}
												</span>
												<span
													class="py-0.2 ml-1 rounded bg-brand-bg-secondary px-1 text-[9px] tracking-wider text-brand-text-secondary uppercase"
												>
													{plugin.category}
												</span>
											</div>
										</button>

										<button
											type="button"
											class="shrink-0 cursor-pointer rounded p-1 text-brand-text-white"
											onclick={() => abrirDetallePlugin(plugin)}
										>
											<IconInfoCircle class="size-3.5" />
										</button>
									</div>

									<!-- Vistas aportadas por el plugin instalado -->
									{#if pluginActivo && pluginActivo.vistas.length > 0}
										<div class="space-y-0.5">
											{#each pluginActivo.vistas as vista (vista.id)}
												{@const idVista = idVistaPlugin(pluginActivo.id, vista.id)}
												{@const esActiva = $activeOption?.nombre === idVista}
												<button
													type="button"
													onclick={() => abrirVista(pluginActivo, vista)}
													class="flex w-full cursor-pointer items-center justify-between rounded bg-brand-bg-secondary px-2 py-1 text-left text-xs transition-colors {esActiva
														? 'bg-brand-bg-secondary font-medium text-brand-text-sky'
														: 'text-brand-text-secondary hover:text-brand-text-primary'}"
												>
													<span class="truncate font-bold">{esActiva ? 'Abierto' : 'Abrir'}</span>
													<IconChevronRight class="size-3 text-brand-text-secondary" />
												</button>
											{/each}
										</div>
									{/if}
								</div>
							{/each}
						{/if}
					</div>
				{/if}
			</div>

			<!-- ============================================================ -->
			<!-- SECCIÓN DESPLEGABLE: DISPONIBLES                             -->
			<!-- ============================================================ -->
			<div>
				<!-- Header acordeón de sección -->
				<button
					type="button"
					onclick={() => (seccionDisponiblesAbierta = !seccionDisponiblesAbierta)}
					class="flex w-full cursor-pointer items-center justify-between bg-brand-bg-primary/50 px-2 py-1.5 text-left text-[11px] font-bold tracking-wider text-brand-text-secondary uppercase transition-colors hover:bg-brand-bg-secondary hover:text-brand-text-primary"
				>
					<div class="flex items-center gap-1.5 truncate">
						{#if seccionDisponiblesAbierta}
							<IconChevronDown class="size-3.5 shrink-0 text-brand-text-secondary" />
						{:else}
							<IconChevronRight class="size-3.5 shrink-0 text-brand-text-secondary" />
						{/if}
						<span class="truncate">{busqueda.trim() ? 'Resultados' : 'Disponibles'}</span>
					</div>
					<span
						class="py-0.2 rounded-full bg-brand-bg-secondary px-1.5 font-mono text-[10px] text-brand-text-secondary"
					>
						{pluginsDisponibles.length}
					</span>
				</button>

				<!-- Contenido desplegable -->
				{#if seccionDisponiblesAbierta}
					<div class="space-y-1">
						{#if pluginsDisponibles.length === 0}
							<div class="p-3 text-center">
								<p class="text-xs text-brand-text-secondary">
									{#if $sincronizandoCatalogo}
										Buscando extensiones...
									{:else if esRemoto && $errorCatalogo}
										No se pudo consultar GitHub: {$errorCatalogo}
									{:else if busqueda.trim()}
										No se encontraron extensiones disponibles para "{busqueda}".
									{:else}
										No hay más extensiones disponibles por ahora.
									{/if}
								</p>
							</div>
						{:else}
							{#each pluginsDisponibles as plugin (plugin.id)}
								{@const seleccionada = esPluginSeleccionado(plugin)}
								<button
									type="button"
									class="group flex w-full cursor-pointer flex-col gap-1 p-2 text-left transition-colors {seleccionada
										? 'border-emerald-600 bg-emerald-800 text-brand-text-white [&>span]:text-brand-text-hover'
										: 'bg-brand-bg-primary hover:bg-brand-bg-secondary'}"
									onclick={() => abrirDetallePlugin(plugin)}
								>
									<div class="grid grid-cols-[36px_1fr] gap-2">
										<div
											class="flex h-full w-full shrink-0 items-center justify-center rounded bg-brand-bg-secondary text-brand-text-primary"
										>
											<plugin.icono class="size-5.5" />
										</div>
										<div class="min-w-0">
											<p class="text-xs leading-tight font-semibold">
												{plugin.nombre}
											</p>
											<p
												class="block w-full truncate text-[11px] {seleccionada
													? 'text-brand-text-white'
													: 'text-brand-text-secondary'}"
											>
												{plugin.descripcion}
											</p>
											<p
												class="font-mono text-[10px] italic {seleccionada
													? 'text-brand-text-white'
													: 'text-brand-text-secondary'}"
											>
												{plugin.autor}
											</p>
										</div>
									</div>

									<div
										class="mt-1 flex items-center justify-between text-[10px] text-brand-text-secondary"
									>
										<span
											class="rounded bg-brand-bg-secondary px-1.5 py-0.5 tracking-wider uppercase"
										>
											{plugin.category}
										</span>
										{#if plugin.instalado}
											<Badge variant="success" class="gap-1 px-1.5 py-0.5 text-[10px]">
												<IconCheck class="size-2.5" />
												<span>Instalado</span>
											</Badge>
										{/if}
									</div>
								</button>
							{/each}
						{/if}
					</div>
				{/if}
			</div>
		</div>

		<!-- PIE DEL PANEL: ALTERNAR BÚSQUEDA LOCAL / EXTERIOR -->
		<div class="shrink-0 border-t border-brand-border bg-brand-bg-primary px-2.5 py-2">
			<div class="flex items-center justify-between gap-2">
				<div class="flex min-w-0 items-center gap-1.5">
					{#if esRemoto}
						<IconWorld class="size-3.5 shrink-0 text-brand-text-sky" />
					{:else}
						<IconFolder class="size-3.5 shrink-0 text-brand-text-secondary" />
					{/if}
					<div class="min-w-0">
						<p class="truncate text-[11px] font-medium text-brand-text-primary">
							{esRemoto ? 'Exterior (GitHub)' : 'Búsqueda local'}
						</p>
						<p class="truncate text-[10px] text-brand-text-secondary">
							{#if $sincronizandoCatalogo}
								Sincronizando...
							{:else if esRemoto && $errorCatalogo}
								Error de conexión
							{:else if esRemoto}
								Repositorio remoto
							{:else}
								Carpeta local
							{/if}
						</p>
					</div>
				</div>

				<Switch
					checked={esRemoto}
					size="sm"
					disabled={$sincronizandoCatalogo}
					aria-label="Alternar búsqueda entre local y exterior"
					onChange={(checked) => void pluginCatalog.cambiarFuente(checked ? 'remoto' : 'local')}
				/>
			</div>
		</div>
	</div>
{/if}
