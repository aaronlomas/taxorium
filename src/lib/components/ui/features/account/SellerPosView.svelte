<script lang="ts">
	import { sellerAuth } from '$lib/features/sellerAuth';
	import Badge from '$lib/components/core/primitives/feedback/Badge.svelte';

	const MODULOS: Record<string, string> = {
		sales: 'Ventas',
		shop: 'Compras',
		products: 'Productos',
		cash: 'Caja',
		customers: 'Clientes',
		inventory: 'Inventario',
		vendors: 'Proveedores'
	};

	let accesos = $derived(
		($sellerAuth?.accesos ?? '')
			.split(',')
			.map((a) => a.trim())
			.filter(Boolean)
	);

	let nombre = $derived(
		[$sellerAuth?.nombres, $sellerAuth?.apellidos].filter(Boolean).join(' ') ||
			$sellerAuth?.usuario ||
			'—'
	);
</script>

<div class="flex h-full flex-col gap-4 p-6">
	<div>
		<h2 class="text-xs font-semibold tracking-wider text-brand-text-secondary uppercase">
			Mi Punto de Venta
		</h2>
		<p class="mt-0.5 text-xs text-brand-text-secondary">
			Informacion de tu cuenta de vendedor y caja asignada.
		</p>
	</div>

	{#if $sellerAuth}
		<div class="flex flex-col gap-3">
			<!-- Datos del vendedor -->
			<div class="rounded-md border border-brand-border bg-brand-bg-primary p-4">
				<h3 class="mb-3 text-xs font-semibold tracking-wide text-brand-text-secondary uppercase">
					Datos del Vendedor
				</h3>
				<div class="grid grid-cols-2 gap-x-6 gap-y-2 text-sm">
					<div>
						<span class="text-brand-text-secondary">Nombre</span>
						<p class="font-medium text-brand-text-primary">{nombre}</p>
					</div>
					<div>
						<span class="text-brand-text-secondary">Usuario</span>
						<p class="font-medium text-brand-text-primary">{$sellerAuth.usuario}</p>
					</div>
				</div>
			</div>

			<!-- Caja / Punto de venta -->
			<div class="rounded-md border border-brand-border bg-brand-bg-primary p-4">
				<h3 class="mb-3 text-xs font-semibold tracking-wide text-brand-text-secondary uppercase">
					Caja / Punto de Venta Asignado
				</h3>
				{#if $sellerAuth.dominio}
					<p class="text-sm font-semibold text-brand-text-primary">{$sellerAuth.dominio}</p>
					<p class="mt-0.5 text-xs text-brand-text-secondary">
						Identificador de caja o terminal asignada a tu usuario.
					</p>
				{:else}
					<p class="text-sm text-brand-text-secondary">Sin caja asignada.</p>
					<p class="mt-0.5 text-xs text-brand-text-secondary">
						Contacta al administrador para que te asigne un punto de venta.
					</p>
				{/if}
			</div>

			<!-- Accesos / Modulos -->
			<div class="rounded-md border border-brand-border bg-brand-bg-primary p-4">
				<h3 class="mb-3 text-xs font-semibold tracking-wide text-brand-text-secondary uppercase">
					Modulos con Acceso
				</h3>
				{#if accesos.length > 0}
					<div class="flex flex-wrap gap-2">
						{#each accesos as modulo (modulo)}
							<Badge variant="info">{MODULOS[modulo] ?? modulo}</Badge>
						{/each}
					</div>
				{:else}
					<p class="text-sm text-brand-text-secondary">Sin modulos asignados.</p>
				{/if}
			</div>
		</div>
	{:else}
		<div class="rounded-md border border-amber-500/20 bg-amber-500/10 p-4 text-sm text-amber-400">
			No hay una sesion de vendedor activa.
		</div>
	{/if}
</div>

