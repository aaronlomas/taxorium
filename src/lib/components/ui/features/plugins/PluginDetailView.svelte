<script lang="ts">
	import { Button, Badge, Scroll } from '$lib/components/core/primitives';
	import {
		IconDownload,
		IconTrash,
		IconFolder,
		IconShieldCheck,
		IconLayoutDashboard,
		IconTerminal2
	} from '@tabler/icons-svelte';
	import { pluginCatalog, type CatalogPlugin } from '$lib/core/plugins/catalog';
	import { activeOption, solicitudNavegacion } from '$lib/features/navigation';
	import { activePlugins } from '$lib/core/plugins';

	interface Props {
		pluginId?: string;
	}

	let { pluginId = 'tx-pl-restaurant' }: Props = $props();

	// Pestaña interna de detalles
	type TabActiva = 'detalles' | 'contribuciones' | 'permisos' | 'base_datos';
	let tabActiva = $state<TabActiva>('detalles');

	// Obtenemos los datos del plugin de forma reactiva desde el catálogo
	let plugin = $derived<CatalogPlugin | undefined>($pluginCatalog.find((p) => p.id === pluginId));

	let estaInstalado = $derived(Boolean(plugin?.instalado));

	function handleInstalar() {
		if (!plugin) return;
		pluginCatalog.instalar(plugin.id);
	}

	function handleDesinstalar() {
		if (!plugin) return;
		pluginCatalog.desinstalar(plugin.id);
	}

	function handleAbrirVistaPrincipal() {
		if (!plugin || !estaInstalado) return;
		const pluginActivo = $activePlugins.find((p) => p.id === plugin?.id);
		if (pluginActivo && pluginActivo.vistas.length > 0) {
			const primeraVista = pluginActivo.vistas[0];
			solicitudNavegacion.set({
				nombre: primeraVista.nombre,
				icono: primeraVista.icono ?? plugin.icono,
				vista: primeraVista.vista,
				props: primeraVista.props
			});
		}
	}
</script>

{#if !plugin}
	<div class="flex h-full w-full items-center justify-center p-6 text-sm text-brand-text-secondary">
		No se encontró información para la extensión con identificador "{pluginId}".
	</div>
{:else}
	<div class="flex h-full w-full flex-col bg-brand-bg-secondary text-brand-text-primary">
		<!-- ENCABEZADO ESTILO VS CODE EXTENSIONS -->
		<header class="shrink-0 border-b border-brand-border bg-brand-bg-primary px-8 py-6">
			<div class="flex flex-col gap-6 md:flex-row md:items-start md:justify-between">
				<div class="flex items-start gap-5">
					<!-- Icono de la Extensión -->
					<div
						class="flex h-18 w-18 shrink-0 items-center justify-center rounded-xl border border-brand-border bg-brand-bg-secondary text-brand-text-primary shadow-inner"
					>
						<plugin.icono class="size-10" />
					</div>

					<!-- Datos descriptivos principales -->
					<div class="space-y-1.5">
						<div class="flex flex-wrap items-center gap-2">
							<h1 class="text-xl leading-tight font-bold">{plugin.nombre}</h1>
							<Badge variant="basic" class="font-mono text-xs">
								v{plugin.version}
							</Badge>
							<Badge variant="basic" class="text-xs tracking-wider uppercase">
								{plugin.rubro}
							</Badge>
							{#if estaInstalado}
								<Badge variant="success" class="text-xs">Instalado</Badge>
							{/if}
						</div>

						<p class="text-xs text-brand-text-secondary">
							Identificador: <span class="font-mono text-brand-text-primary">{plugin.id}</span>
							<span class="mx-1.5">•</span>
							Autor: <span class="text-brand-text-primary">{plugin.autor}</span>
						</p>

						<p class="max-w-2xl text-sm text-brand-text-secondary">
							{plugin.descripcion}
						</p>
					</div>
				</div>

				<!-- Botones de Acción (Instalar / Desinstalar) -->
				<div class="flex shrink-0 items-center gap-2.5">
					{#if !estaInstalado}
						<Button
							variant="primary"
							size="sm"
							onclick={handleInstalar}
						>
							<IconDownload class="size-4" />
							Instalar
						</Button>
					{:else}
						<Button
							variant="outline"
							size="sm"
							onclick={handleAbrirVistaPrincipal}
						>
							<IconLayoutDashboard class="size-4" />
							<span>Abrir Rubro</span>
						</Button>

						<Button
							variant="danger"
							size="sm"
							onclick={handleDesinstalar}
						>
							<IconTrash class="size-4" />
							<span>Desinstalar</span>
						</Button>
					{/if}
				</div>
			</div>

			<!-- Pestañas de Navegación del Detalle -->
			<div class="mt-6 flex border-b border-brand-border text-xs font-medium">
				<button
					type="button"
					class="border-b-2 px-4 py-2 transition-colors {tabActiva === 'detalles'
						? 'border-brand-text-primary font-semibold text-brand-text-primary'
						: 'border-transparent text-brand-text-secondary hover:text-brand-text-primary'}"
					onclick={() => (tabActiva = 'detalles')}
				>
					Detalles
				</button>
				<button
					type="button"
					class="border-b-2 px-4 py-2 transition-colors {tabActiva === 'contribuciones'
						? 'border-brand-text-primary font-semibold text-brand-text-primary'
						: 'border-transparent text-brand-text-secondary hover:text-brand-text-primary'}"
					onclick={() => (tabActiva = 'contribuciones')}
				>
					Contribuciones
				</button>
				<button
					type="button"
					class="border-b-2 px-4 py-2 transition-colors {tabActiva === 'permisos'
						? 'border-brand-text-primary font-semibold text-brand-text-primary'
						: 'border-transparent text-brand-text-secondary hover:text-brand-text-primary'}"
					onclick={() => (tabActiva = 'permisos')}
				>
					Permisos
				</button>
				<button
					type="button"
					class="border-b-2 px-4 py-2 transition-colors {tabActiva === 'base_datos'
						? 'border-brand-text-primary font-semibold text-brand-text-primary'
						: 'border-transparent text-brand-text-secondary hover:text-brand-text-primary'}"
					onclick={() => (tabActiva = 'base_datos')}
				>
					Base de Datos
				</button>
			</div>
		</header>

		<!-- CUERPO DE LA VISTA -->
		<Scroll class="flex-1 p-8" orientation="vertical">
			<div class="mx-auto max-w-4xl space-y-6">
				{#if tabActiva === 'detalles'}
					<!-- Pestaña: Detalles -->
					<section class="space-y-4">
						<div class="rounded-xl border border-brand-border bg-brand-bg-primary p-5">
							<h3 class="text-sm font-semibold tracking-wide text-brand-text-secondary uppercase">
								Ubicación Local del Paquete
							</h3>
							<div
								class="mt-2.5 flex items-center gap-2 rounded-lg border border-brand-border bg-brand-bg-secondary p-3 font-mono text-xs text-brand-text-primary"
							>
								<IconFolder class="size-4 text-brand-text-secondary" />
								<span>{plugin.rutaLocal}</span>
							</div>
							<p class="mt-2 text-xs text-brand-text-secondary">
								En modo desarrollo local, el sistema lee los manifiestos, esquemas y componentes
								directamente desde esta carpeta sin empaquetado remoto.
							</p>
						</div>

						<div class="rounded-xl border border-brand-border bg-brand-bg-primary p-5">
							<h3 class="text-sm font-semibold tracking-wide text-brand-text-secondary uppercase">
								Arquitectura Híbrida Desacoplada
							</h3>
							<p class="mt-2 text-xs leading-relaxed text-brand-text-secondary">
								Esta extensión está diseñada bajo el modelo híbrido estilo VS Code: la base lógica
								de facturación y SUNAT permanece inalterada en el core 'taxor', mientras que los
								salones, comandas, mesas y pedidos operan como una capa de extensión independiente
								con su propio archivo de base de datos.
							</p>
						</div>
					</section>
				{:else if tabActiva === 'contribuciones'}
					<!-- Pestaña: Contribuciones -->
					<section class="space-y-4">
						<div class="rounded-xl border border-brand-border bg-brand-bg-primary p-5">
							<h3 class="text-sm font-semibold tracking-wide text-brand-text-secondary uppercase">
								Vistas Contribuidas (Sidebar y Pestañas)
							</h3>
							<div class="mt-3 divide-y divide-brand-border">
								{#each plugin.vistas as vista (vista.id)}
									<div class="flex items-center justify-between py-2.5">
										<div class="flex items-center gap-2.5">
											{#if vista.icono}
												<vista.icono class="size-4 text-brand-text-secondary" />
											{:else}
												<IconLayoutDashboard class="size-4 text-brand-text-secondary" />
											{/if}
											<span class="text-sm font-medium text-brand-text-primary">{vista.nombre}</span
											>
										</div>
										<Badge variant="basic" class="font-mono text-[11px]">
											{vista.ubicacion}
										</Badge>
									</div>
								{/each}
							</div>
						</div>

						<div class="rounded-xl border border-brand-border bg-brand-bg-primary p-5">
							<h3 class="text-sm font-semibold tracking-wide text-brand-text-secondary uppercase">
								Comandos Contribuidos
							</h3>
							<div class="mt-3 divide-y divide-brand-border">
								{#each plugin.comandos as cmd (cmd.id)}
									<div class="flex items-center justify-between py-2.5">
										<div class="flex items-center gap-2.5">
											<IconTerminal2 class="size-4 text-brand-text-secondary" />
											<span class="text-sm font-medium text-brand-text-primary">{cmd.titulo}</span>
										</div>
										<div class="flex items-center gap-2">
											{#if cmd.categoria}
												<Badge variant="basic" class="text-[10px] uppercase">
													{cmd.categoria}
												</Badge>
											{/if}
											<span class="font-mono text-xs text-brand-text-secondary">{cmd.id}</span>
										</div>
									</div>
								{/each}
							</div>
						</div>
					</section>
				{:else if tabActiva === 'permisos'}
					<!-- Pestaña: Permisos Core -->
					<section class="space-y-4">
						<div class="rounded-xl border border-brand-border bg-brand-bg-primary p-5">
							<h3 class="text-sm font-semibold tracking-wide text-brand-text-secondary uppercase">
								Permisos Declarados en manifest.json
							</h3>
							<p class="mt-1 text-xs text-brand-text-secondary">
								La extensión solicita acceso a los siguientes subsistemas del SDK local:
							</p>

							<div class="mt-4 grid grid-cols-1 gap-2.5 sm:grid-cols-2">
								{#each plugin.permisos as permiso (permiso)}
									<div
										class="flex items-center gap-2.5 rounded-lg border border-brand-border bg-brand-bg-secondary p-3"
									>
										<IconShieldCheck class="size-4 text-emerald-400" />
										<span class="font-mono text-xs font-medium text-brand-text-primary"
											>{permiso}</span
										>
									</div>
								{/each}
							</div>
						</div>
					</section>
				{:else if tabActiva === 'base_datos'}
					<!-- Pestaña: Base de Datos -->
					<section class="space-y-4">
						<div class="rounded-xl border border-brand-border bg-brand-bg-primary p-5">
							<div class="flex items-center justify-between">
								<h3 class="text-sm font-semibold tracking-wide text-brand-text-secondary uppercase">
									Esquema Aislado de la Extensión ({plugin.schemaFile})
								</h3>
								<Badge variant="basic" class="font-mono text-xs">SQLite</Badge>
							</div>

							<p class="mt-2 text-xs text-brand-text-secondary">
								Este archivo se aloja fuera del núcleo de facturación para proteger la integridad de
								los comprobantes fiscales y los registros de auditoría SUNAT.
							</p>

							<div
								class="mt-4 rounded-lg border border-brand-border bg-brand-bg-secondary p-4 font-mono text-xs text-brand-text-secondary"
							>
								<p class="font-semibold text-brand-text-primary">
									Tablas Gestionadas por la Extensión:
								</p>
								<ul class="mt-2 list-inside list-disc space-y-1">
									<li>ambientes_mesas (salones, terrazas, zonas)</li>
									<li>mesas (capacidad, estados libre/ocupada/cuenta)</li>
									<li>comandas y comandas_detalles (pedidos en salón)</li>
									<li>producto_insumos (recetas y descuento de insumos)</li>
								</ul>
							</div>
						</div>
					</section>
				{/if}
			</div>
		</Scroll>
	</div>
{/if}
