<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { cashClient, type CajaMovimiento, type CajaSesion } from '$lib/features/cash';
	import {
		IconCash,
		IconCreditCard,
		IconDeviceMobile,
		IconBuildingBank,
		IconArrowUpRight,
		IconArrowDownLeft
	} from '@tabler/icons-svelte';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		sesion: CajaSesion | null;
	}

	let { isOpen = $bindable(false), onClose, sesion }: Props = $props();

	let movimientos = $state<CajaMovimiento[]>([]);
	let cargando = $state(false);

	$effect(() => {
		if (isOpen && sesion) {
			cargando = true;
			cashClient
				.getMovimientos(sesion.id)
				.then((res) => {
					movimientos = res;
				})
				.catch((err) => {
					console.error('Error cargando movimientos:', err);
				})
				.finally(() => {
					cargando = false;
				});
		} else {
			movimientos = [];
		}
	});
</script>

<Modal
	bind:isOpen
	{onClose}
	title={sesion ? `Detalle de Caja — Turno #${sesion.id} (${sesion.nombre})` : 'Detalle de Sesión'}
>
	{#if sesion}
		<div class="grid w-170 max-w-full gap-2 p-4 text-sm max-h-[80vh] overflow-y-auto">
			<!-- Metadatos de la sesión -->
			<div class="grid grid-cols-2 gap-3 rounded-md border border-brand-border bg-brand-bg-secondary p-3 text-xs sm:grid-cols-4">
				<div>
					<span class="block text-brand-text-secondary">Cajero:</span>
					<span class="font-semibold text-brand-text-primary">{sesion.vendedor_nombre}</span>
				</div>
				<div>
					<span class="block text-brand-text-secondary">Estado:</span>
					<span class="font-semibold {sesion.estado === 'abierta' ? 'text-emerald-400' : 'text-brand-text-secondary'} uppercase">
						{sesion.estado}
					</span>
				</div>
				<div>
					<span class="block text-brand-text-secondary">Apertura:</span>
					<span class="text-brand-text-primary">{sesion.fecha_apertura}</span>
				</div>
				<div>
					<span class="block text-brand-text-secondary">Cierre:</span>
					<span class="text-brand-text-primary">{sesion.fecha_cierre || 'En curso'}</span>
				</div>
			</div>

			<!-- Desglose por método de pago -->
			<div>
				<span class="mb-1 block text-xs font-semibold uppercase tracking-wider text-brand-text-secondary">
					Recaudación por Medio de Pago
				</span>
				<div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
					<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
						<div class="flex items-center gap-1 text-xs text-emerald-400">
							<IconCash size={15} />
							<span>Efectivo</span>
						</div>
						<p class="mt-1 font-bold text-brand-text-primary">S/ {sesion.total_ventas_efectivo.toFixed(2)}</p>
					</div>

					<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
						<div class="flex items-center gap-1 text-xs text-blue-400">
							<IconCreditCard size={15} />
							<span>Tarjetas (POS)</span>
						</div>
						<p class="mt-1 font-bold text-brand-text-primary">S/ {sesion.total_ventas_tarjeta.toFixed(2)}</p>
					</div>

					<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
						<div class="flex items-center gap-1 text-xs text-purple-400">
							<IconDeviceMobile size={15} />
							<span>Yape / Plin</span>
						</div>
						<p class="mt-1 font-bold text-brand-text-primary">S/ {sesion.total_ventas_billetera.toFixed(2)}</p>
					</div>

					<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
						<div class="flex items-center gap-1 text-xs text-cyan-400">
							<IconBuildingBank size={15} />
							<span>Transferencia</span>
						</div>
						<p class="mt-1 font-bold text-brand-text-primary">S/ {sesion.total_ventas_transferencia.toFixed(2)}</p>
					</div>
				</div>
			</div>

			<!-- Cuadre de Arqueo si la sesión está cerrada -->
			{#if sesion.estado === 'cerrada'}
				<div class="rounded-md border border-brand-border bg-brand-bg-primary p-3">
					<span class="mb-2 block text-xs font-semibold uppercase tracking-wider text-brand-text-secondary">
						Resultado del Arqueo
					</span>
					<div class="grid grid-cols-3 gap-2 text-xs">
						<div>
							<span class="block text-brand-text-secondary">Efectivo Esperado:</span>
							<span class="font-bold text-brand-text-primary">S/ {(sesion.monto_esperado_efectivo ?? 0).toFixed(2)}</span>
						</div>
						<div>
							<span class="block text-brand-text-secondary">Efectivo Real Contado:</span>
							<span class="font-bold text-brand-text-primary">S/ {(sesion.monto_cierre_efectivo ?? 0).toFixed(2)}</span>
						</div>
						<div>
							<span class="block text-brand-text-secondary">Diferencia:</span>
							<span class="font-bold {Math.abs(sesion.diferencia_efectivo ?? 0) < 0.01 ? 'text-emerald-400' : (sesion.diferencia_efectivo ?? 0) > 0 ? 'text-blue-400' : 'text-rose-400'}">
								{#if Math.abs(sesion.diferencia_efectivo ?? 0) < 0.01}
									Exacto (S/ 0.00)
								{:else if (sesion.diferencia_efectivo ?? 0) > 0}
									+ Sobrante S/ {(sesion.diferencia_efectivo ?? 0).toFixed(2)}
								{:else}
									- Faltante S/ {Math.abs(sesion.diferencia_efectivo ?? 0).toFixed(2)}
								{/if}
							</span>
						</div>
					</div>
					{#if sesion.nota_cierre}
						<p class="mt-2 text-xs text-brand-text-secondary italic">
							Nota: {sesion.nota_cierre}
						</p>
					{/if}
				</div>
			{/if}

			<!-- Lista de Movimientos -->
			<div>
				<span class="mb-2 block text-xs font-semibold uppercase tracking-wider text-brand-text-secondary">
					Historial de Movimientos ({movimientos.length})
				</span>

				{#if cargando}
					<p class="py-4 text-center text-xs text-brand-text-secondary">Cargando movimientos...</p>
				{:else if movimientos.length === 0}
					<p class="py-4 text-center text-xs text-brand-text-secondary">Sin movimientos registrados.</p>
				{:else}
					<div class="max-h-52 overflow-y-auto rounded border border-brand-border">
						<table class="w-full text-left text-xs">
							<thead class="bg-brand-bg-secondary text-brand-text-secondary sticky top-0">
								<tr>
									<th class="p-2">Hora</th>
									<th class="p-2">Tipo</th>
									<th class="p-2">Método</th>
									<th class="p-2">Motivo</th>
									<th class="p-2 text-right">Importe</th>
								</tr>
							</thead>
							<tbody class="divide-y divide-brand-border">
								{#each movimientos as mov}
									<tr class="hover:bg-brand-bg-secondary/50">
										<td class="p-2 text-brand-text-secondary">{mov.fecha.split(' ')[1] || mov.fecha}</td>
										<td class="p-2">
											<span class="inline-flex items-center gap-1 rounded px-1.5 py-0.5 text-[10px] font-semibold {mov.tipo === 'ingreso' ? 'bg-emerald-950/60 text-emerald-400' : 'bg-rose-950/60 text-rose-400'}">
												{#if mov.tipo === 'ingreso'}
													<IconArrowDownLeft size={12} />
												{:else}
													<IconArrowUpRight size={12} />
												{/if}
												{mov.tipo.toUpperCase()}
											</span>
										</td>
										<td class="p-2">{mov.metodo_pago}</td>
										<td class="p-2 max-w-xs truncate">{mov.motivo}</td>
										<td class="p-2 text-right font-medium {mov.tipo === 'ingreso' ? 'text-emerald-400' : 'text-rose-400'}">
											{mov.tipo === 'ingreso' ? '+' : '-'} S/ {mov.monto.toFixed(2)}
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</div>

			<div class="flex justify-end border-t border-brand-border pt-3">
				<Button variant="outline" onclick={onClose}>Cerrar</Button>
			</div>
		</div>
	{/if}
</Modal>

