<script lang="ts">
	import { Badge, Scroll } from '$lib/components/core/primitives';
	import { IconChefHat, IconCheck, IconDatabase, IconFileCode } from '@tabler/icons-svelte';
	import { RUTA_PLUGIN_RESTAURANT } from '$lib/core/plugins/manifest';

	interface Props {
		pluginId?: string;
		pluginNombre?: string;
		rutaLocal?: string;
	}

	let {
		pluginId = 'tx-pl-restaurant',
		pluginNombre = 'Restaurante y Comandas',
		rutaLocal = RUTA_PLUGIN_RESTAURANT
	}: Props = $props();

	let sdkStatus = $state({
		vouchersReady: true,
		draftsReady: true,
		cashReady: true
	});
</script>

<div class="flex h-full w-full flex-col bg-brand-bg-secondary text-brand-text-primary">
	<!-- Encabezado de la Extensión Activa -->
	<header
		class="flex shrink-0 items-center justify-between border-b border-brand-border bg-brand-bg-primary px-6 py-4"
	>
		<div class="flex items-center gap-3">
			<div
				class="flex h-10 w-10 items-center justify-center rounded-lg border border-brand-border bg-brand-bg-secondary text-brand-text-primary"
			>
				<IconChefHat class="size-6" />
			</div>
			<div>
				<div class="flex items-center gap-2">
					<h1 class="text-base leading-none font-semibold">{pluginNombre}</h1>
					<Badge variant="success" class="text-xs">Extensión Activa</Badge>
				</div>
				<p class="mt-1 text-xs text-brand-text-secondary">
					ID: {pluginId} • Espacio de trabajo local desacoplado
				</p>
			</div>
		</div>

		<div class="flex items-center gap-2">
			<Badge variant="basic" class="text-xs">Core SDK: taxor v1.0</Badge>
		</div>
	</header>

	<!-- Contenido Principal -->
	<Scroll class="flex-1 p-6" orientation="vertical">
		<div class="mx-auto max-w-4xl space-y-6">
			<!-- Banner de Estado de Conexión con el SDK Taxor -->
			<div class="rounded-xl border border-brand-border bg-brand-bg-primary p-5 shadow-sm">
				<h2 class="text-sm font-semibold tracking-wide text-brand-text-secondary uppercase">
					Canales de Integración con el Core
				</h2>
				<p class="mt-1 text-xs text-brand-text-secondary">
					La extensión opera de manera autónoma en su propio directorio y consume exclusivamente los
					servicios del SDK local.
				</p>

				<div class="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-3">
					<div class="rounded-lg border border-brand-border bg-brand-bg-secondary p-3">
						<div class="flex items-center justify-between">
							<span class="text-xs font-medium text-brand-text-secondary">taxor.drafts</span>
							<IconCheck class="size-4 text-emerald-400" />
						</div>
						<p class="mt-2 text-xs font-semibold text-brand-text-primary">Comandas y Pedidos</p>
						<p class="mt-1 text-[11px] text-brand-text-secondary">
							Persistencia en borrador con etiqueta 'restaurante'.
						</p>
					</div>

					<div class="rounded-lg border border-brand-border bg-brand-bg-secondary p-3">
						<div class="flex items-center justify-between">
							<span class="text-xs font-medium text-brand-text-secondary">taxor.vouchers</span>
							<IconCheck class="size-4 text-emerald-400" />
						</div>
						<p class="mt-2 text-xs font-semibold text-brand-text-primary">Emisión SUNAT</p>
						<p class="mt-1 text-[11px] text-brand-text-secondary">
							Conversión atómica de cuenta a boleta o factura.
						</p>
					</div>

					<div class="rounded-lg border border-brand-border bg-brand-bg-secondary p-3">
						<div class="flex items-center justify-between">
							<span class="text-xs font-medium text-brand-text-secondary">taxor.cash</span>
							<IconCheck class="size-4 text-emerald-400" />
						</div>
						<p class="mt-2 text-xs font-semibold text-brand-text-primary">Control de Caja</p>
						<p class="mt-1 text-[11px] text-brand-text-secondary">
							Vinculación de cobros de mesa a la sesión abierta.
						</p>
					</div>
				</div>
			</div>

			<!-- Directorio y Entorno de la Extensión -->
			<div class="rounded-xl border border-brand-border bg-brand-bg-primary p-5 shadow-sm">
				<div class="flex items-center justify-between">
					<div>
						<h2 class="text-sm font-semibold tracking-wide text-brand-text-secondary uppercase">
							Ruta de la Extensión en Desarrollo
						</h2>
						<p class="mt-1 font-mono text-xs text-brand-text-primary">
							{rutaLocal}
						</p>
					</div>
				</div>

				<div class="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-2">
					<div
						class="flex items-start gap-3 rounded-lg border border-brand-border bg-brand-bg-secondary p-3.5"
					>
						<IconFileCode class="mt-0.5 size-5 shrink-0 text-brand-text-secondary" />
						<div>
							<h3 class="text-xs font-semibold text-brand-text-primary">Manifiesto Declarativo</h3>
							<p class="mt-0.5 text-xs text-brand-text-secondary">
								El archivo manifest.json define las vistas de salón, los comandos de apertura de
								mesas y los permisos de acceso al SDK.
							</p>
						</div>
					</div>

					<div
						class="flex items-start gap-3 rounded-lg border border-brand-border bg-brand-bg-secondary p-3.5"
					>
						<IconDatabase class="mt-0.5 size-5 shrink-0 text-brand-text-secondary" />
						<div>
							<h3 class="text-xs font-semibold text-brand-text-primary">
								Base de Datos Desacoplada
							</h3>
							<p class="mt-0.5 text-xs text-brand-text-secondary">
								El archivo schema.sql maneja las tablas de mesas, ambientes y comandas sin alterar
								la base de datos de facturación.
							</p>
						</div>
					</div>
				</div>
			</div>
		</div>
	</Scroll>
</div>
