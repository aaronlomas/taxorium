<script lang="ts">
	import { Button, Badge, Scroll } from '$lib/components/core/primitives';
	import {
		IconDownload,
		IconTrash,
		IconFolder,
		IconShieldCheck,
		IconLayoutDashboard,
		IconTerminal2,
		IconBrandGithub
	} from '@tabler/icons-svelte';
	import { pluginCatalog, type CatalogPlugin } from '$lib/core/plugins/catalog';
	import { extraerTablasSchemaSql, leerArchivoPluginTexto } from '$lib/core/plugins/details';
	import { idVistaPlugin } from '$lib/core/plugins/ids';
	import { activeOption, solicitudNavegacion } from '$lib/features/navigation';
	import { activePlugins } from '$lib/core/plugins';
	import { sellerAuth } from '$lib/features/sellerAuth';
	import PluginDetailsMarkdown from './PluginDetailsMarkdown.svelte';

	interface Props {
		pluginId?: string;
	}

	let { pluginId = 'tx-comensal' }: Props = $props();

	// Pestaña interna de detalles
	type TabActiva = 'detalles' | 'contribuciones' | 'permisos' | 'base_datos';
	let tabActiva = $state<TabActiva>('detalles');

	// Obtenemos los datos del plugin de forma reactiva desde el catálogo
	let plugin = $derived<CatalogPlugin | undefined>($pluginCatalog.find((p) => p.id === pluginId));

	let estaInstalado = $derived(Boolean(plugin?.instalado));
	let esVendedor = $derived(Boolean($sellerAuth));

	let detailsMarkdown = $state<string | null>(null);
	let detailsLoading = $state(false);
	let tablasSchema = $state<string[]>([]);

	$effect(() => {
		const ruta = plugin?.rutaLocal;
		const archivoDetalles = plugin?.detailsFile ?? 'DETAILS.md';
		const archivoSchema = plugin?.schemaFile ?? 'schema.sql';

		if (!ruta) {
			detailsMarkdown = null;
			tablasSchema = [];
			detailsLoading = false;
			return;
		}

		let cancelado = false;
		detailsLoading = true;
		detailsMarkdown = null;
		tablasSchema = [];

		Promise.all([
			leerArchivoPluginTexto(ruta, archivoDetalles),
			leerArchivoPluginTexto(ruta, archivoSchema)
		]).then(([detalles, sql]) => {
			if (cancelado) return;
			detailsMarkdown = detalles;
			tablasSchema = sql ? extraerTablasSchemaSql(sql) : [];
			detailsLoading = false;
		});

		return () => {
			cancelado = true;
		};
	});

	function handleInstalar() {
		if (esVendedor) return;
		if (!plugin) return;
		pluginCatalog.instalar(plugin.id);
	}

	function handleDesinstalar() {
		if (esVendedor) return;
		if (!plugin) return;
		pluginCatalog.desinstalar(plugin.id);
	}

	function handleAbrirVistaPrincipal() {
		if (!plugin || !estaInstalado) return;
		const pluginActivo = $activePlugins.find((p) => p.id === plugin?.id);
		if (pluginActivo && pluginActivo.vistas.length > 0) {
			const primeraVista = pluginActivo.vistas[0];
			solicitudNavegacion.set({
				nombre: idVistaPlugin(plugin.id, primeraVista.id),
				titulo: primeraVista.nombre,
				pluginId: plugin.id,
				icono: primeraVista.icono ?? plugin.icono,
				vista: primeraVista.vista,
				props: primeraVista.props,
				accesoRequerido: primeraVista.accesoRequerido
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
					{#if plugin.repository}
						<a
							href={plugin.repository}
							target="_blank"
							rel="noopener noreferrer"
							class="hover:border-brand-border-active inline-flex items-center gap-1.5 rounded-md border border-brand-border bg-brand-bg-secondary px-3 py-1.5 text-xs font-medium text-brand-text-secondary transition-colors hover:text-brand-text-primary"
						>
							<IconBrandGithub class="size-4" />
							Ver en GitHub
						</a>
					{/if}
					{#if !estaInstalado}
						{#if !esVendedor}
							<Button variant="primary" size="sm" onclick={handleInstalar}>
								<IconDownload class="size-4" />
								Instalar
							</Button>
						{/if}
					{:else}
						<Button variant="outline" size="sm" onclick={handleAbrirVistaPrincipal}>
							<IconLayoutDashboard class="size-4" />
							<span>Abrir Rubro</span>
						</Button>

						{#if !esVendedor}
							<Button variant="danger" size="sm" onclick={handleDesinstalar}>
								<IconTrash class="size-4" />
								<span>Desinstalar</span>
							</Button>
						{/if}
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
					<!-- Pestaña: Detalles (renderizada desde DETAILS.md de la extensión) -->
					<section class="space-y-4">
						{#if detailsLoading}
							<div
								class="rounded-xl border border-brand-border bg-brand-bg-primary p-6 text-xs text-brand-text-secondary"
							>
								Cargando presentación de la extensión ({plugin.detailsFile})...
							</div>
						{:else if detailsMarkdown}
							<div class="rounded-xl border border-brand-border bg-brand-bg-primary p-6">
								<PluginDetailsMarkdown content={detailsMarkdown} rutaLocal={plugin.rutaLocal} />
							</div>
						{:else}
							<div
								class="rounded-xl border border-brand-border bg-brand-bg-primary p-5 text-xs text-brand-text-secondary"
							>
								Esta extensión no incluye un archivo <code class="font-mono text-brand-text-primary"
									>{plugin.detailsFile}</code
								>. El desarrollador puede agregarlo en la raíz del paquete para personalizar su
								presentación, imágenes, stickers y colores.
							</div>
						{/if}

						<div class="rounded-xl border border-brand-border bg-brand-bg-primary p-5">
							<h3 class="text-sm font-semibold tracking-wide text-brand-text-secondary uppercase">
								Ubicación del Paquete
							</h3>
							<div
								class="mt-2.5 flex items-center gap-2 rounded-lg border border-brand-border bg-brand-bg-secondary p-3 font-mono text-xs text-brand-text-primary"
							>
								<IconFolder class="size-4 text-brand-text-secondary" />
								<span>{plugin.rutaLocal}</span>
							</div>
							{#if plugin.repository}
								<div
									class="mt-2 flex items-center gap-2 rounded-lg border border-brand-border bg-brand-bg-secondary p-3 font-mono text-xs text-brand-text-primary"
								>
									<IconBrandGithub class="size-4 text-brand-text-secondary" />
									<a
										href={plugin.repository}
										target="_blank"
										rel="noopener noreferrer"
										class="hover:underline">{plugin.repository}</a
									>
								</div>
							{/if}
							<p class="mt-2 text-xs text-brand-text-secondary">
								{plugin.repository
									? 'Se muestran las rutas por políticas de auditorías.'
									: 'En modo desarrollo local.'}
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
								{#if tablasSchema.length > 0}
									<ul class="mt-2 list-inside list-disc space-y-1">
										{#each tablasSchema as tabla (tabla)}
											<li>{tabla}</li>
										{/each}
									</ul>
								{:else}
									<p class="mt-2 text-brand-text-secondary">
										No se detectaron tablas declaradas en {plugin.schemaFile}.
									</p>
								{/if}
							</div>
						</div>
					</section>
				{/if}
			</div>
		</Scroll>
	</div>
{/if}
