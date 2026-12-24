<script lang="ts">
	import { onMount } from 'svelte';
	import { Badge, Scroll, Search } from '$lib/components/core/primitives';
	import { productsStore } from '$lib/features/products';

	let busqueda = $state('');

	onMount(() => {
		void productsStore.load();
	});

	const resultados = $derived.by(() => {
		const termino = busqueda.trim().toLowerCase();
		return $productsStore
			.filter((producto) => {
				if (!termino) return true;
				const campos = [
					producto.nombre,
					producto.codigo_interno ?? '',
					producto.marca ?? '',
					producto.categoria ?? ''
				];
				return campos.some((campo) => campo.toLowerCase().includes(termino));
			})
			.sort((a, b) => a.nombre.localeCompare(b.nombre, 'es'));
	});

	function simboloMoneda(moneda?: string | null): string {
		const codigo = (moneda ?? '').toUpperCase();
		if (codigo === 'PEN') return 'S/.';
		if (codigo === 'USD') return '$';
		return moneda ?? '';
	}

	function formatearPrecio(valor: number, moneda?: string | null): string {
		const numero = Number(valor ?? 0);
		const monto = (Number.isFinite(numero) ? numero : 0).toFixed(2);
		const simbolo = simboloMoneda(moneda);
		return simbolo ? `${simbolo} ${monto}` : monto;
	}
</script>

<div class="flex h-full min-h-0 flex-col">
	<header class="flex shrink-0 flex-col gap-0.5 p-3 pb-2">
		<h1 class="text-base font-semibold text-brand-text-primary">Productos</h1>
		<span class="text-xs text-brand-text-secondary">{resultados.length} producto(s)</span>
	</header>

	<div class="shrink-0 px-3 pb-2">
		<Search bind:value={busqueda} placeholder="Buscar producto..." />
	</div>

	<Scroll orientation="vertical" class="min-h-0 flex-1" contentClass="flex flex-col gap-2 p-3 pt-0">
		{#if $productsStore.length === 0}
			<p class="py-8 text-center text-sm text-brand-text-secondary">
				No hay productos registrados.
			</p>
		{:else if resultados.length === 0}
			<p class="py-8 text-center text-sm text-brand-text-secondary">
				No se encontraron productos...
			</p>
		{:else}
			{#each resultados as producto (producto.id)}
				<div
					class="flex flex-col gap-2 rounded-xl border border-brand-border bg-brand-bg-primary p-3"
				>
					<div class="flex items-start justify-between gap-3">
						<div class="flex min-w-0 flex-1 flex-col gap-1">
							<div class="flex flex-wrap items-center gap-1.5">
								<span class="text-sm font-medium text-brand-text-primary">{producto.nombre}</span>
								{#if producto.categoria}
									<Badge variant="basic">{producto.categoria}</Badge>
								{/if}
								{#if !producto.activo}
									<Badge variant="warning">Inactivo</Badge>
								{/if}
							</div>

							<span class="text-xs text-brand-text-secondary">
								{#if producto.codigo_interno}{producto.codigo_interno} ·
								{/if}{producto.codigo_unidad}
							</span>

							{#if producto.marca}
								<span class="text-xs text-brand-text-secondary">{producto.marca}</span>
							{/if}
						</div>

						<div
							class="shrink-0 text-right font-mono text-sm font-semibold text-brand-text-primary"
						>
							{formatearPrecio(producto.precio_unitario_venta, producto.moneda)}
						</div>
					</div>
				</div>
			{/each}
		{/if}
	</Scroll>
</div>
