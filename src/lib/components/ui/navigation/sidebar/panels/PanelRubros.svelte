<script lang="ts">
	import { Search, Badge } from '$lib/components/core/primitives';
	import {
		IconPuzzle,
		IconChevronRight,
		IconChevronDown,
		IconCheck,
		IconInfoCircle
	} from '@tabler/icons-svelte';
	import { pluginCatalog, type CatalogPlugin } from '$lib/core/plugins/catalog';
	import { activePlugins } from '$lib/core/plugins';
	import { activeOption } from '$lib/features/navigation';
	import type { ElementoNavegacion } from '../navigation';
	import PluginDetailView from '$lib/components/ui/features/plugins/PluginDetailView.svelte';

	interface Props {
		onSeleccionarOpcion?: (opcion: ElementoNavegacion) => void;
	}

	let { onSeleccionarOpcion }: Props = $props();

	let busqueda = $state('');
	let seccionInstaladosAbierta = $state(true);
	let seccionDisponiblesAbierta = $state(true);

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
			nombre: `Extensión: ${plugin.nombre}`,
			icono: plugin.icono,
			vista: PluginDetailView,
			props: { pluginId: plugin.id }
		};

		activeOption.set(opcion);
		onSeleccionarOpcion?.(opcion);
	}
</script>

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
							<div class="grid gap-1 bg-linear-to-br from-olive-500 from-30% via-olive-700 to-amber-500 to-90% bg-size-[160%_160%] bg-center hover:bg-bottom-right transition-[background-position] duration-300 ease-in-out p-2">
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
										{#each pluginActivo.vistas as vista (vista.nombre)}
											{@const esActiva = $activeOption?.nombre === vista.nombre}
											<button
												type="button"
												onclick={() => {
													const opcion: ElementoNavegacion = {
														nombre: vista.nombre,
														icono: vista.icono ?? pluginActivo.icono,
														vista: vista.vista,
														props: vista.props,
														accesoRequerido: vista.accesoRequerido
													};
													activeOption.set(opcion);
													onSeleccionarOpcion?.(opcion);
												}}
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
								{#if busqueda.trim()}
									No se encontraron extensiones disponibles para "{busqueda}".
								{:else}
									No hay más extensiones disponibles por ahora.
								{/if}
							</p>
						</div>
					{:else}
						{#each pluginsDisponibles as plugin (plugin.id)}
							<button
								type="button"
								class="group flex w-full cursor-pointer flex-col gap-1 p-2 text-left transition-colors {$activeOption?.nombre ===
								`Extensión: ${plugin.nombre}`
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
											class="block w-full truncate text-[11px] {$activeOption?.nombre ===
											`Extensión: ${plugin.nombre}`
												? 'text-brand-text-white'
												: 'text-brand-text-secondary'}"
										>
											{plugin.descripcion}
										</p>
										<p
											class="font-mono text-[10px] italic {$activeOption?.nombre ===
											`Extensión: ${plugin.nombre}`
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
</div>
