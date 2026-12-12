<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { type CajaSesion } from '$lib/features/cash';
	import {
		IconCash,
		IconCreditCard,
		IconDeviceMobile,
		IconBuildingBank
	} from '@tabler/icons-svelte';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		sesion: CajaSesion | null;
	}

	let { isOpen = $bindable(false), onClose, sesion }: Props = $props();
</script>

<Modal
	bind:isOpen
	{onClose}
	title={sesion ? `Detalle de Caja — Turno #${sesion.id} (${sesion.nombre})` : 'Detalle de Sesión'}
>
	{#if sesion}
		<div class="grid max-h-[80vh] w-170 max-w-full gap-2 p-3 text-sm text-brand-text-secondary">
			<!-- Metadatos de la sesión -->
			<div
				class="grid grid-cols-2 gap-3 rounded-md border border-brand-border bg-brand-bg-secondary p-3 text-xs sm:grid-cols-4"
			>
				<div>
					<span class="block">Cajero:</span>
					<span class="font-semibold text-brand-text-primary">{sesion.vendedor_nombre}</span>
				</div>
				<div>
					<span class="block">Estado:</span>
					<span
						class="font-semibold {sesion.estado === 'abierta' ? 'text-emerald-400' : ''} uppercase"
					>
						{sesion.estado}
					</span>
				</div>
				<div>
					<span class="block">Apertura:</span>
					<span class="text-brand-text-primary">{sesion.fecha_apertura}</span>
				</div>
				<div>
					<span class="block">Cierre:</span>
					<span class="text-brand-text-primary">{sesion.fecha_cierre || 'En curso'}</span>
				</div>
			</div>

			<!-- Desglose por método de pago -->
			<div>
				<span
					class="mb-1 block text-xs font-semibold tracking-wider text-brand-text-secondary uppercase"
				>
					Recaudación por Medio de Pago
				</span>
				<div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
					<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
						<div class="flex items-center gap-1 text-xs text-emerald-400">
							<IconCash size={15} />
							<span>Efectivo</span>
						</div>
						<p class="mt-1 font-bold text-brand-text-primary">
							S/ {sesion.total_ventas_efectivo.toFixed(2)}
						</p>
					</div>

					<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
						<div class="flex items-center gap-1 text-xs text-blue-400">
							<IconCreditCard size={15} />
							<span>Tarjetas (POS)</span>
						</div>
						<p class="mt-1 font-bold text-brand-text-primary">
							S/ {sesion.total_ventas_tarjeta.toFixed(2)}
						</p>
					</div>

					<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
						<div class="flex items-center gap-1 text-xs text-purple-400">
							<IconDeviceMobile size={15} />
							<span>Yape / Plin</span>
						</div>
						<p class="mt-1 font-bold text-brand-text-primary">
							S/ {sesion.total_ventas_billetera.toFixed(2)}
						</p>
					</div>

					<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
						<div class="flex items-center gap-1 text-xs text-cyan-400">
							<IconBuildingBank size={15} />
							<span>Transferencia</span>
						</div>
						<p class="mt-1 font-bold text-brand-text-primary">
							S/ {sesion.total_ventas_transferencia.toFixed(2)}
						</p>
					</div>
				</div>
			</div>

			<!-- Cuadre de Arqueo si la sesión está cerrada -->
			{#if sesion.estado === 'cerrada'}
				<div
					class="rounded-md border border-brand-border bg-brand-bg-primary p-3 text-brand-text-secondary"
				>
					<span class="mb-2 block text-xs font-semibold tracking-wider uppercase">
						Resultado del Arqueo
					</span>
					<div class="grid grid-cols-3 gap-2 text-xs">
						<div>
							<span class="block">Efectivo Esperado:</span>
							<span class="font-bold text-brand-text-primary"
								>S/ {(sesion.monto_esperado_efectivo ?? 0).toFixed(2)}</span
							>
						</div>
						<div>
							<span class="block">Efectivo Real Contado:</span>
							<span class="font-bold text-brand-text-primary"
								>S/ {(sesion.monto_cierre_efectivo ?? 0).toFixed(2)}</span
							>
						</div>
						<div>
							<span class="block">Diferencia:</span>
							<span
								class="font-bold {Math.abs(sesion.diferencia_efectivo ?? 0) < 0.01
									? 'text-emerald-400'
									: (sesion.diferencia_efectivo ?? 0) > 0
										? 'text-blue-400'
										: 'text-rose-400'}"
							>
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
						<p class="mt-2 text-xs italic">
							Nota: {sesion.nota_cierre}
						</p>
					{/if}
				</div>
			{/if}

			<div class="flex justify-end pt-3">
				<Button variant="outline" onclick={onClose}>Cerrar</Button>
			</div>
		</div>
	{/if}
</Modal>
