<script lang="ts">
	import type { Comanda, DetalleEstado, Mesa } from '$lib/features/complements/restaurant/types';
	import { restaurantStore } from '$lib/features/complements/restaurant';
	import { productsStore } from '$lib/features/products';
	import { Button, Input, Modal, Number as NumberInput } from '$lib/components/core/primitives';
	import { Badge } from '$lib/components/shadcn/badge';
	import { Separator } from '$lib/components/shadcn/separator';

	interface Props {
		mesa: Mesa;
		comanda: Comanda | null;
		loadingComanda?: boolean;
		onclose: () => void;
		onopencobro: () => void;
	}

	let {
		mesa,
		comanda,
		loadingComanda = false,
		onclose,
		onopencobro
	}: Props = $props();

	// Estado para nueva comanda
	let mozoNuevo = $state('Mozo 1');
	let personasNuevo = $state(4);

	$effect(() => {
		personasNuevo = mesa.capacidad;
	});

	// Estado para agregar item
	let selectedProductId = $state<number | null>(null);
	let cantidadItem = $state(1);
	let notasItem = $state('');
	let filtroProducto = $state('');
	let isAddingItem = $state(false);

	// Lista de productos filtrada
	let productosDisponibles = $derived(
		$productsStore.filter((p) => p.activo && p.nombre.toLowerCase().includes(filtroProducto.toLowerCase()))
	);

	let productoSeleccionado = $derived(
		$productsStore.find((p) => p.id === selectedProductId) ?? null
	);

	// Total acumulado de la comanda (excluyendo anulados)
	let totalComanda = $derived.by(() => {
		if (!comanda?.detalles) return 0;
		return comanda.detalles
			.filter((d) => d.estado !== 'anulado')
			.reduce((acc, d) => acc + (d.importe || d.cantidad * d.precio_unitario), 0);
	});

	async function handleAbrirComanda() {
		try {
			await restaurantStore.crearComanda({
				mozo: mozoNuevo,
				numeroPersonas: personasNuevo
			});
		} catch (e) {
			console.error('Error al abrir comanda:', e);
		}
	}

	async function handleAgregarItem() {
		if (!productoSeleccionado) return;
		isAddingItem = true;
		try {
			await restaurantStore.agregarDetalle({
				productoId: productoSeleccionado.id,
				cantidad: cantidadItem,
				precioUnitario: productoSeleccionado.precio_unitario_venta,
				notas: notasItem.trim() ? notasItem.trim() : null
			});
			// Reset form
			selectedProductId = null;
			cantidadItem = 1;
			notasItem = '';
			filtroProducto = '';
		} catch (e) {
			console.error('Error al agregar item:', e);
		} finally {
			isAddingItem = false;
		}
	}

	async function handleAvanzarEstadoDetalle(detalleId: number, estadoActual: DetalleEstado) {
		let siguienteEstado: DetalleEstado = 'cocinando';
		if (estadoActual === 'pedido') siguienteEstado = 'cocinando';
		else if (estadoActual === 'cocinando') siguienteEstado = 'servido';
		else if (estadoActual === 'servido') return; // ya completado

		await restaurantStore.cambiarEstadoDetalle(detalleId, siguienteEstado);
	}

	async function handleAnularDetalle(detalleId: number) {
		await restaurantStore.cambiarEstadoDetalle(detalleId, 'anulado');
	}

	async function handleSolicitarCuenta() {
		const nuevoEstado = mesa.estado === 'cuenta_solicitada' ? 'ocupada' : 'cuenta_solicitada';
		await restaurantStore.cambiarEstadoMesa(mesa.id, nuevoEstado);
	}

	async function handleLimpiarMesa() {
		await restaurantStore.cambiarEstadoMesa(mesa.id, 'libre');
		onclose();
	}
</script>

<aside class="flex h-full flex-col border-l border-brand-border bg-brand-bg-primary text-slate-100 shadow-xl w-full max-w-md lg:max-w-lg">
	<!-- Header del panel -->
	<div class="flex items-center justify-between border-b border-brand-border bg-brand-bg-secondary p-4">
		<div>
			<div class="flex items-center gap-2">
				<span class="text-xs font-semibold uppercase tracking-wider text-slate-400">Mesa</span>
				<span class="text-xl font-bold text-sky-400">#{mesa.numero}</span>
				<Badge variant="outline" class="text-xs uppercase">
					{mesa.estado}
				</Badge>
			</div>
			<p class="text-xs text-slate-400 mt-0.5">Capacidad: {mesa.capacidad} personas</p>
		</div>

		<button
			type="button"
			class="rounded p-1.5 text-slate-400 hover:bg-white/10 hover:text-white transition-colors cursor-pointer"
			onclick={onclose}
			aria-label="Cerrar panel"
		>
			<svg class="size-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
				<line x1="18" y1="6" x2="6" y2="18"></line>
				<line x1="6" y1="6" x2="18" y2="18"></line>
			</svg>
		</button>
	</div>

	<!-- Contenido dinámico según el estado -->
	<div class="flex-1 overflow-y-auto p-4 space-y-4">
		{#if mesa.estado === 'sucia'}
			<!-- Estado Sucia / Requiere Limpieza -->
			<div class="flex flex-col items-center justify-center p-8 text-center rounded-lg border border-rose-500/30 bg-rose-950/20 space-y-3">
				<div class="p-3 bg-rose-500/20 text-rose-400 rounded-full">
					<svg class="size-8" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
						<path d="M3 21h18" />
						<path d="M5 21V7l8-4v18" />
						<path d="M19 21V11l-6-4" />
					</svg>
				</div>
				<h4 class="text-base font-semibold text-rose-200">Mesa desocupada pendiente de limpieza</h4>
				<p class="text-xs text-slate-400">
					La comanda anterior ha sido cobrada y cerrada. Una vez limpia y desinfectada la mesa, márcala como lista para nuevos comensales.
				</p>
				<Button variant="secondary" size="md" class="mt-2" onclick={handleLimpiarMesa}>
					Marcar como Limpia y Disponible
				</Button>
			</div>
		{:else if mesa.estado === 'libre' && !comanda}
			<!-- Estado Libre: Formulario para Abrir Mesa -->
			<div class="space-y-4 rounded-lg border border-brand-border bg-brand-bg-secondary/40 p-4">
				<h4 class="text-sm font-semibold text-slate-200 flex items-center gap-2">
					<svg class="size-4 text-emerald-400" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
						<circle cx="12" cy="12" r="10" />
						<polyline points="12 6 12 12 16 14" />
					</svg>
					Abrir Comanda para Mesa {mesa.numero}
				</h4>
				<p class="text-xs text-slate-400">
					Inicia el servicio para sentar a los comensales y comenzar a tomar pedidos.
				</p>

				<div class="space-y-3 pt-2">
					<div>
						<label for="personas-input" class="text-xs text-slate-300 block mb-1">Número de personas:</label>
						<input
							id="personas-input"
							type="number"
							min="1"
							max="30"
							bind:value={personasNuevo}
							class="w-full bg-brand-bg-primary border border-brand-border rounded px-3 py-1.5 text-sm text-white focus:outline-none focus:border-sky-400"
						/>
					</div>

					<div>
						<label for="mozo-input" class="text-xs text-slate-300 block mb-1">Mozo / Atendido por:</label>
						<input
							id="mozo-input"
							type="text"
							bind:value={mozoNuevo}
							placeholder="Ej. Mozo 1, Carlos..."
							class="w-full bg-brand-bg-primary border border-brand-border rounded px-3 py-1.5 text-sm text-white focus:outline-none focus:border-sky-400"
						/>
					</div>

					<Button variant="primary" size="md" class="w-full mt-3" onclick={handleAbrirComanda}>
						Ocupar Mesa y Crear Comanda
					</Button>
				</div>
			</div>
		{:else if loadingComanda}
			<div class="flex items-center justify-center p-12 text-slate-400 text-sm">
				Cargando información de comanda...
			</div>
		{:else if comanda}
			<!-- Comanda Activa -->
			<!-- Info Comanda -->
			<div class="rounded-lg border border-brand-border bg-brand-bg-secondary/50 p-3 space-y-1.5 text-xs">
				<div class="flex items-center justify-between text-slate-300">
					<span class="font-medium text-white">{comanda.numero_comanda}</span>
					<Badge variant="outline" class="text-[10px]">
						{comanda.estado}
					</Badge>
				</div>
				<div class="flex items-center justify-between text-slate-400 text-[11px]">
					<span>Mozo: <strong class="text-slate-200">{comanda.mozo ?? 'No asignado'}</strong></span>
					<span>Comensales: <strong class="text-slate-200">{comanda.numero_personas}</strong></span>
				</div>
			</div>

			<!-- Formulario para agregar productos a la comanda -->
			<div class="rounded-lg border border-brand-border bg-brand-bg-secondary/40 p-3 space-y-3">
				<h5 class="text-xs font-semibold text-slate-300 uppercase tracking-wider">
					+ Agregar Producto a la Comanda
				</h5>

				<!-- Filtro / Selector de producto -->
				<div class="space-y-1.5">
					<input
						type="text"
						placeholder="Buscar producto (ej. Pollo a la brasa, Gaseosa...)"
						bind:value={filtroProducto}
						class="w-full bg-brand-bg-primary border border-brand-border rounded px-2.5 py-1.5 text-xs text-white placeholder-slate-500 focus:outline-none focus:border-sky-400"
					/>

					{#if filtroProducto.trim()}
						<div class="max-h-36 overflow-y-auto rounded border border-brand-border bg-brand-bg-primary p-1 space-y-1">
							{#each productosDisponibles.slice(0, 8) as prod (prod.id)}
								<button
									type="button"
									class={[
										'w-full flex items-center justify-between rounded px-2 py-1.5 text-xs text-left cursor-pointer transition-colors',
										selectedProductId === prod.id ? 'bg-blue-900 text-white' : 'hover:bg-brand-bg-secondary text-slate-300'
									]}
									onclick={() => {
										selectedProductId = prod.id;
										filtroProducto = prod.nombre;
									}}
								>
									<span class="font-medium">{prod.nombre}</span>
									<span class="text-slate-400 font-mono">S/ {prod.precio_unitario_venta.toFixed(2)}</span>
								</button>
							{/each}
						</div>
					{/if}
				</div>

				{#if productoSeleccionado}
					<div class="grid grid-cols-4 gap-2 pt-1 items-end">
						<div class="col-span-1">
							<label for="cant-input" class="text-[10px] text-slate-400 block mb-0.5">Cant:</label>
							<input
								id="cant-input"
								type="number"
								min="1"
								step="1"
								bind:value={cantidadItem}
								class="w-full bg-brand-bg-primary border border-brand-border rounded px-2 py-1 text-xs text-white text-center focus:outline-none focus:border-sky-400"
							/>
						</div>

						<div class="col-span-3">
							<label for="notas-input" class="text-[10px] text-slate-400 block mb-0.5">
								Notas de cocina (ej. papas bien fritas):
							</label>
							<input
								id="notas-input"
								type="text"
								placeholder="Sin ensalada, parte pecho..."
								bind:value={notasItem}
								class="w-full bg-brand-bg-primary border border-brand-border rounded px-2 py-1 text-xs text-white placeholder-slate-500 focus:outline-none focus:border-sky-400"
							/>
						</div>
					</div>

					<Button
						variant="primary"
						size="sm"
						class="w-full"
						disabled={isAddingItem}
						onclick={handleAgregarItem}
					>
						{isAddingItem ? 'Agregando...' : `Agregar S/ ${(cantidadItem * productoSeleccionado.precio_unitario_venta).toFixed(2)}`}
					</Button>
				{/if}
			</div>

			<Separator />

			<!-- Lista de Detalles / Pedidos de la Mesa -->
			<div class="space-y-2">
				<div class="flex items-center justify-between text-xs font-semibold text-slate-300 uppercase tracking-wider">
					<span>Consumos Actuales</span>
					<span class="text-slate-400">{comanda.detalles.filter((d) => d.estado !== 'anulado').length} ítems</span>
				</div>

				{#if comanda.detalles.length === 0}
					<p class="text-center py-6 text-xs text-slate-500 italic">
						No hay pedidos registrados en esta comanda aún.
					</p>
				{:else}
					<div class="space-y-2">
						{#each comanda.detalles as detalle (detalle.id)}
							<div
								class={[
									'flex flex-col rounded-lg border p-2.5 transition-colors text-xs',
									detalle.estado === 'anulado'
										? 'border-brand-border bg-brand-bg-secondary/20 opacity-50'
										: 'border-brand-border bg-brand-bg-secondary/60'
								]}
							>
								<!-- Fila Principal -->
								<div class="flex items-start justify-between gap-2">
									<div class="flex-1">
										<div class="flex items-center gap-1.5 font-medium text-white">
											<span class="font-bold text-sky-400">{detalle.cantidad}x</span>
											<span class={detalle.estado === 'anulado' ? 'line-through text-slate-400' : ''}>
												{detalle.producto_nombre}
											</span>
										</div>
										{#if detalle.notas}
											<div class="mt-1 flex items-center gap-1 text-[11px] text-amber-300 font-mono bg-amber-950/40 px-1.5 py-0.5 rounded w-fit">
												<svg class="size-3 shrink-0" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
													<path d="M12 20h9" />
													<path d="M16.5 3.5a2.121 2.121 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z" />
												</svg>
												{detalle.notas}
											</div>
										{/if}
									</div>

									<div class="text-right">
										<div class="font-bold font-mono text-white">
											S/ {detalle.importe.toFixed(2)}
										</div>
										<div class="text-[10px] text-slate-400">
											c/u S/ {detalle.precio_unitario.toFixed(2)}
										</div>
									</div>
								</div>

								<!-- Fila de Estado de Cocina / Control -->
								{#if detalle.estado !== 'anulado'}
									<div class="mt-2.5 flex items-center justify-between border-t border-white/5 pt-2">
										<div class="flex items-center gap-1.5">
											<span class="text-[10px] text-slate-400">Estado:</span>
											<button
												type="button"
												class={[
													'px-2 py-0.5 rounded text-[10px] font-semibold uppercase tracking-wider cursor-pointer transition-colors',
													detalle.estado === 'pedido'
														? 'bg-amber-950/60 text-amber-300 border border-amber-500/40 hover:bg-amber-900/60'
														: detalle.estado === 'cocinando'
															? 'bg-sky-950/60 text-sky-300 border border-sky-500/40 hover:bg-sky-900/60'
															: 'bg-emerald-950/60 text-emerald-300 border border-emerald-500/40'
												]}
												onclick={() => handleAvanzarEstadoDetalle(detalle.id, detalle.estado)}
												title="Clic para avanzar estado en cocina"
											>
												{detalle.estado} {detalle.estado !== 'servido' ? '➔' : '✓'}
											</button>
										</div>

										<button
											type="button"
											class="text-[10px] text-rose-400 hover:text-rose-300 cursor-pointer"
											onclick={() => handleAnularDetalle(detalle.id)}
										>
											Anular
										</button>
									</div>
								{/if}
							</div>
						{/each}
					</div>
				{/if}
			</div>
		{/if}
	</div>

	<!-- Footer del panel: Total y Acciones de Cobro -->
	{#if comanda && comanda.detalles.length > 0}
		<div class="border-t border-brand-border bg-brand-bg-secondary p-4 space-y-3">
			<div class="flex items-center justify-between text-sm">
				<span class="text-slate-400 font-medium">Total de la mesa:</span>
				<span class="text-2xl font-bold font-mono text-emerald-400">
					S/ {totalComanda.toFixed(2)}
				</span>
			</div>

			<div class="grid grid-cols-2 gap-2">
				<Button
					variant="outline"
					size="md"
					class="w-full text-xs"
					onclick={handleSolicitarCuenta}
				>
					{mesa.estado === 'cuenta_solicitada' ? 'Desmarcar Cuenta' : 'Pedir Cuenta'}
				</Button>

				<Button
					variant="secondary"
					size="md"
					class="w-full text-xs font-semibold"
					onclick={onopencobro}
				>
					Cobrar / Cerrar
				</Button>
			</div>
		</div>
	{/if}
</aside>
