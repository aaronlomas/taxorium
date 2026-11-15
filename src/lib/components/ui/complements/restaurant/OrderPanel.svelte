<script lang="ts">
	import type { Comanda, DetalleEstado, Mesa } from '$lib/features/complements/restaurant/types';
	import { restaurantStore } from '$lib/features/complements/restaurant';
	import { productsStore } from '$lib/features/products';
	import {
		Button,
		Input,
		Modal,
		Notifier,
		Number as NumberInput,
		Select
	} from '$lib/components/core/primitives';
	import { Badge } from '$lib/components/shadcn/badge';
	import { Separator } from '$lib/components/shadcn/separator';

	interface Props {
		mesa: Mesa;
		comanda: Comanda | null;
		loadingComanda?: boolean;
		onclose: () => void;
		onopencobro: () => void;
	}

	let { mesa, comanda, loadingComanda = false, onclose, onopencobro }: Props = $props();

	// Estado para nueva comanda
	let mozoNuevo = $state('Mozo 1');
	let personasNuevo = $state(4);

	$effect(() => {
		personasNuevo = mesa.capacidad;
	});

	// Estado para agregar item
	// `Select` usa `$bindable('')`; enlazar `undefined` lanza props_invalid_value.
	let selectedProductId = $state<string | number>('');
	let cantidadItem = $state(1);
	let notasItem = $state('');
	let isAddingItem = $state(false);

	// Mensajes solo de JavaScript (validaciones de UI) -> Notifier
	let aviso = $state<{
		tone: 'info' | 'warning' | 'success' | 'danger';
		title: string;
		texto: string;
	} | null>(null);

	// Lista de productos filtrada
	let productosDisponibles = $derived(
		$productsStore.filter((p) => p.activo)
	);

	let productoSeleccionado = $derived(
		selectedProductId === ''
			? null
			: ($productsStore.find((p) => String(p.id) === String(selectedProductId)) ?? null)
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
		} catch {
			// El error de base de datos se registra en el log desde el store.
		}
	}

	async function handleAgregarItem() {
		if (!productoSeleccionado) {
			aviso = {
				tone: 'warning',
				title: 'Producto requerido',
				texto: 'Selecciona un producto antes de agregarlo a la comanda.'
			};
			return;
		}
		if (!Number.isFinite(cantidadItem) || cantidadItem < 1) {
			aviso = {
				tone: 'warning',
				title: 'Cantidad inválida',
				texto: 'La cantidad debe ser al menos 1.'
			};
			return;
		}
		isAddingItem = true;
		try {
			await restaurantStore.agregarDetalle({
				productoId: productoSeleccionado.id,
				cantidad: cantidadItem,
				precioUnitario: productoSeleccionado.precio_unitario_venta,
				notas: notasItem.trim() ? notasItem.trim() : null
			});
			// Reset form
			selectedProductId = '';
			cantidadItem = 1;
			notasItem = '';
		} catch {
			// El error de base de datos se registra en el log desde el store.
		} finally {
			isAddingItem = false;
		}
	}

	async function handleAvanzarEstadoDetalle(detalleId: number, estadoActual: DetalleEstado) {
		let siguienteEstado: DetalleEstado = 'cocinando';
		if (estadoActual === 'pedido') siguienteEstado = 'cocinando';
		else if (estadoActual === 'cocinando') siguienteEstado = 'servido';
		else if (estadoActual === 'servido') return; // ya completado

		try {
			await restaurantStore.cambiarEstadoDetalle(detalleId, siguienteEstado);
		} catch {
			// El error de base de datos se registra en el log desde el store.
		}
	}

	async function handleAnularDetalle(detalleId: number) {
		try {
			await restaurantStore.cambiarEstadoDetalle(detalleId, 'anulado');
		} catch {
			// El error de base de datos se registra en el log desde el store.
		}
	}

	async function handleSolicitarCuenta() {
		const nuevoEstado = mesa.estado === 'cuenta_solicitada' ? 'ocupada' : 'cuenta_solicitada';
		try {
			await restaurantStore.cambiarEstadoMesa(mesa.id, nuevoEstado);
		} catch {
			// El error de base de datos se registra en el log desde el store.
		}
	}

	async function handleLimpiarMesa() {
		try {
			await restaurantStore.cambiarEstadoMesa(mesa.id, 'libre');
			onclose();
		} catch {
			// El error de base de datos se registra en el log desde el store.
		}
	}
</script>

<aside
	class="flex h-full w-full max-w-sm flex-col border-l border-brand-border bg-brand-bg-secondary text-brand-text-secondary shadow-xl sm:max-w-md"
>
	<!-- Header del panel -->
	<div class="flex items-center justify-between border-b border-brand-border p-2">
		<h1 class="text-sm font-bold">COMANDA</h1>
		<button
			type="button"
			class="cursor-pointer rounded-full bg-red-500 p-1 text-white transition-colors hover:bg-red-400"
			onclick={onclose}
			aria-label="Cerrar panel"
		>
			<svg fill="none" stroke="currentColor" stroke-width="2" class="size-5" viewBox="0 0 24 24"
				><path d="M18 6 6 18M6 6l12 12" /></svg
			>
		</button>
	</div>

	<!-- BUSCADOR Y LISTADO -->

	<div class="flex flex-col gap-2 p-1 text-brand-text-secondary">
		<!-- Contenido dinámico según el estado -->

		{#if mesa.estado === 'sucia'}
			<!-- Estado Sucia / Requiere Limpieza -->
			<div
				class="flex flex-col items-center justify-center rounded border border-rose-500/30 bg-rose-950/20 p-8 text-center"
			>
				<div class="rounded-full bg-rose-500/20 p-3 text-rose-400">
					<svg fill="none" stroke="currentColor" stroke-width="2" class="size-8" viewBox="0 0 24 24"
						><path d="M3 21h18M5 21V7l8-4v18m6 0V11l-6-4" /></svg
					>
				</div>
				<h4 class="text-base font-semibold text-rose-200">Mesa desocupada pendiente de limpieza</h4>
				<p class="text-xs">
					La comanda anterior ha sido cobrada y cerrada. Una vez limpia y desinfectada la mesa,
					márcala como lista para nuevos comensales.
				</p>
				<Button variant="secondary" size="md" class="mt-2" onclick={handleLimpiarMesa}>
					Marcar como Limpia y Disponible
				</Button>
			</div>
		{:else if mesa.estado === 'libre' && !comanda}
			<!-- Estado Libre: Formulario para Abrir Mesa -->
			<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
				<h4 class="flex items-center gap-2 text-sm font-semibold">
					<svg
						fill="none"
						stroke="currentColor"
						stroke-width="2"
						class="size-4 text-emerald-400"
						viewBox="0 0 24 24"><circle cx="12" cy="12" r="10" /><path d="M12 6v6l4 2" /></svg
					>
					Mesa #{mesa.numero}
				</h4>

				<div>
					<NumberInput
						id="personas-input"
						label="Número de personas"
						min={1}
						max={30}
						bind:value={personasNuevo}
					/>

					<Input
						id="mozo-input"
						label="Mozo / Atendido por"
						placeholder="Ej. Mozo 1, Carlos..."
						bind:value={mozoNuevo}
					/>

					<Button
						variant="primary"
						size="md"
						class="mt-3 w-full"
						hotkey="Enter"
						onclick={handleAbrirComanda}
					>
						Ocupar Mesa y Crear Comanda
					</Button>
				</div>
			</div>
		{:else if loadingComanda}
			<div class="flex items-center justify-center p-12 text-sm">
				Cargando información de comanda...
			</div>
		{:else if comanda}
			<!-- Comanda Activa -->
			<!-- Info Comanda -->
			<div class="rounded border border-brand-border bg-brand-bg-primary p-2 text-xs">
				<div class="flex items-center justify-between">
					<span class="font-medium text-blue-400">{comanda.numero_comanda}</span>
					<Badge variant="outline" class="text-[10px]">
						{comanda.estado}
					</Badge>
				</div>
				<div class="flex items-center justify-between text-[11px]">
					<span
						>Mozo: <strong class="text-brand-text-primary">{comanda.mozo ?? 'No asignado'}</strong
						></span
					>
					<span
						>Comensales: <strong class="text-brand-text-primary">{comanda.numero_personas}</strong
						></span
					>
				</div>
			</div>

			<!-- Formulario para agregar productos a la comanda -->
			<div class="gap-2 rounded border border-brand-border bg-brand-bg-primary p-2">
				<!-- Selector de producto -->
				<div>
					<Select
						id="producto-select"
						label="Agrega el producto"
						placeholder="Buscar producto..."
						search
						bind:value={selectedProductId}
						options={productosDisponibles.map((prod) => ({
							value: prod.id,
							label: `${prod.nombre} - S/ ${prod.precio_unitario_venta.toFixed(2)}`
						}))}
					/>
				</div>

        <!-- CANTIDAD - NOTAS y BOTON AGREGAR -->
				{#if productoSeleccionado}
					<div class="flex flex-col gap-2">
						<div class="grid grid-cols-4 items-end gap-2 pt-1">
							<div class="col-span-1">
								<NumberInput
									id="cant-input"
									label="Cant."
									min={1}
									step={1}
									bind:value={cantidadItem}
								/>
							</div>

							<div class="col-span-3">
								<Input
									id="notas-input"
									label="Notas de cocina (ej. papas bien fritas)"
									placeholder="Sin ensalada, parte pecho..."
									bind:value={notasItem}
								/>
							</div>
						</div>

						<Button
							variant="primary"
							size="sm"
							class="w-full"
							hotkey="Enter"
							disabled={isAddingItem}
							onclick={handleAgregarItem}
						>
							{isAddingItem
								? 'Agregando...'
								: `Agregar S/ ${(cantidadItem * productoSeleccionado.precio_unitario_venta).toFixed(2)}`}
						</Button>
					</div>
				{/if}
			</div>

			<!-- Lista de Detalles / Pedidos de la Mesa -->
			<div>
				<div
					class="flex items-center justify-between rounded text-xs font-semibold tracking-wider uppercase"
				>
					<span>Consumos Actuales</span>
					<span>{comanda.detalles.filter((d) => d.estado !== 'anulado').length} ítems</span>
				</div>

				{#if comanda.detalles.length === 0}
					<p class="py-6 text-center text-xs italic">
						No hay pedidos registrados en esta comanda aún.
					</p>
				{:else}
					<div class="rounded bg-brand-bg-primary">
						{#each comanda.detalles as detalle (detalle.id)}
							<div
								class={[
									'flex flex-col rounded border p-2 text-xs transition-colors',
									detalle.estado === 'anulado'
										? 'border-brand-border bg-brand-bg-secondary opacity-50'
										: 'border-brand-border bg-brand-bg-primary'
								]}
							>
								<!-- Fila Principal -->
								<div class="flex items-start justify-between gap-2">
									<div class="flex-1">
										<div class="flex items-center gap-1.5 font-medium text-brand-text-primary">
											<span class="font-bold text-sky-400">{detalle.cantidad}x</span>
											<span class={detalle.estado === 'anulado' ? 'line-through' : ''}>
												{detalle.producto_nombre}
											</span>
										</div>
										{#if detalle.notas}
											<div
												class="mt-1 flex w-fit items-center gap-1 rounded bg-amber-950/40 px-1.5 py-0.5 font-mono text-[11px] text-amber-300"
											>
												<svg
													fill="none"
													stroke="currentColor"
													stroke-width="2"
													class="size-3 shrink-0"
													viewBox="0 0 24 24"
													><path d="M12 20h9M16.5 3.5a2.121 2.121 0 0 1 3 3L7 19l-4 1 1-4z" /></svg
												>
												{detalle.notas}
											</div>
										{/if}
									</div>

									<div class="text-right">
										<div class="font-mono font-bold text-brand-text-primary">
											S/ {detalle.importe.toFixed(2)}
										</div>
										<div class="text-[10px]">
											c/u S/ {detalle.precio_unitario.toFixed(2)}
										</div>
									</div>
								</div>

								<!-- Fila de Estado de Cocina / Control -->
								{#if detalle.estado !== 'anulado'}
									<div
										class="mt-2.5 flex items-center justify-between border-t border-white/5 pt-2"
									>
										<div class="flex items-center gap-1.5">
											<span class="text-[10px]">Estado:</span>
											<button
												type="button"
												class={[
													'cursor-pointer rounded px-2 py-0.5 text-[10px] font-semibold tracking-wider uppercase transition-colors',
													detalle.estado === 'pedido'
														? 'border border-amber-500/40 bg-amber-950/60 text-amber-300 hover:bg-amber-900/60'
														: detalle.estado === 'cocinando'
															? 'border border-sky-500/40 bg-sky-950/60 text-sky-300 hover:bg-sky-900/60'
															: 'border border-emerald-500/40 bg-emerald-950/60 text-emerald-300'
												]}
												onclick={() => handleAvanzarEstadoDetalle(detalle.id, detalle.estado)}
											>
												{detalle.estado}
												{detalle.estado !== 'servido' ? '➔' : '✓'}
											</button>
										</div>

										<button
											type="button"
											class="cursor-pointer text-[10px] text-rose-400 hover:text-rose-300"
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
		<div class="m-1 rounded border border-brand-border bg-brand-bg-primary p-4">
			<div class="flex items-center justify-between text-sm">
				<span class="font-medium text-slate-400">Total de la mesa:</span>
				<span class="font-mono text-2xl font-bold text-emerald-400">
					S/ {totalComanda.toFixed(2)}
				</span>
			</div>

			<div class="grid grid-cols-2 gap-2">
				<Button variant="outline" size="md" class="w-full text-xs" onclick={handleSolicitarCuenta}>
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

{#if aviso}
	<Notifier isOpen={true} tone={aviso.tone} title={aviso.title} onClose={() => (aviso = null)}>
		{aviso.texto}
	</Notifier>
{/if}
