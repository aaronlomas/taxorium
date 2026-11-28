<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Badge from '$lib/components/core/primitives/feedback/Badge.svelte';
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { cashStore, type CajaSesion } from '$lib/features/cash';
	import {
		IconLock,
		IconCash,
		IconCreditCard,
		IconDeviceMobile,
		IconBuildingBank,
		IconX
	} from '@tabler/icons-svelte';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		sesion: CajaSesion;
		onCerrada?: () => void;
	}

	let { isOpen = $bindable(false), onClose, sesion, onCerrada }: Props = $props();

	let montoContado = $state<number | string>('');
	let notaCierre = $state('');
	let cargando = $state(false);
	let error = $state<string | null>(null);

	$effect(() => {
		if (isOpen) {
			montoContado = '';
			notaCierre = '';
			error = null;
			cargando = false;
		}
	});

	const efectivoEsperado = $derived(sesion.saldo_actual_efectivo);
	const contadoNum = $derived(Number(montoContado) || 0);
	const tieneMontoIngresado = $derived(
		montoContado !== '' && Number.isFinite(Number(montoContado))
	);
	const diferencia = $derived(tieneMontoIngresado ? contadoNum - efectivoEsperado : 0);
	const resultadoArqueoTexto = $derived.by(() => {
		if (!tieneMontoIngresado) return 'Ingrese el efectivo contado';
		if (Math.abs(diferencia) < 0.01) return 'Cuadre exacto (S/ 0.00)';
		if (diferencia > 0) return `+ Sobrante: S/ ${diferencia.toFixed(2)}`;
		return `- Faltante: S/ ${Math.abs(diferencia).toFixed(2)}`;
	});
	const resultadoArqueoClass = $derived.by(() => {
		if (!tieneMontoIngresado)
			return 'border-brand-border bg-brand-bg-secondary text-brand-text-secondary';
		if (Math.abs(diferencia) < 0.01)
			return 'border-emerald-500/40 bg-emerald-950/30 text-emerald-300';
		if (diferencia > 0) return 'border-blue-500/40 bg-blue-950/30 text-blue-300';
		return 'border-rose-500/40 bg-rose-950/30 text-rose-300';
	});

	async function handleCerrar() {
		if (!tieneMontoIngresado) {
			error = 'Debe ingresar el efectivo físico contado en el cajón.';
			return;
		}

		if (contadoNum < 0) {
			error = 'El efectivo contado no puede ser negativo.';
			return;
		}

		cargando = true;
		error = null;

		try {
			await cashStore.cerrarCaja({
				sesion_id: sesion.id,
				monto_cierre_efectivo: contadoNum,
				nota_cierre: notaCierre.trim() || undefined
			});

			onCerrada?.();
			onClose();
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			cargando = false;
		}
	}
</script>

<Modal bind:isOpen {onClose} title="Arqueo y Cierre de Turno de Caja">
	<div class="grid w-150 max-w-full gap-4 p-4 text-sm">
		<!-- Cabecera de la sesión -->
		<div class="rounded-md border border-brand-border bg-brand-bg-secondary p-3">
			<div class="flex items-center justify-between">
				<div>
					<h3 class="font-semibold text-brand-text-primary">
						{sesion.nombre} — Turno #{sesion.id}
					</h3>
					<p class="text-xs text-brand-text-secondary">
						Cajero: <span class="font-medium text-brand-text-primary">{sesion.vendedor_nombre}</span
						>
						• Apertura: {sesion.fecha_apertura}
					</p>
				</div>
				<Badge textClass="text-brand-text-warning">Cierre en Proceso</Badge>
			</div>
		</div>

		<!-- Resumen de recaudación por medio de pago (PEI-WEB & SUNAT) -->
		<div>
			<span class="mb-1 block text-xs font-semibold text-brand-text-secondary uppercase">
				Recaudación Total del Turno por Método de Pago
			</span>
			<div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
				<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
					<div class="flex items-center gap-1.5 text-xs text-emerald-400">
						<IconCash size={16} />
						<span>Efectivo</span>
					</div>
					<p class="mt-1 text-base font-bold text-brand-text-primary">
						S/ {sesion.total_ventas_efectivo.toFixed(2)}
					</p>
				</div>

				<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
					<div class="flex items-center gap-1.5 text-xs text-blue-400">
						<IconCreditCard size={16} />
						<span>POS / Tarjetas</span>
					</div>
					<p class="mt-1 text-base font-bold text-brand-text-primary">
						S/ {sesion.total_ventas_tarjeta.toFixed(2)}
					</p>
				</div>

				<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
					<div class="flex items-center gap-1.5 text-xs text-purple-400">
						<IconDeviceMobile size={16} />
						<span>Yape/Plin</span>
					</div>
					<p class="mt-1 text-base font-bold text-brand-text-primary">
						S/ {sesion.total_ventas_billetera.toFixed(2)}
					</p>
				</div>

				<div class="rounded border border-brand-border bg-brand-bg-primary p-2">
					<div class="flex items-center gap-1.5 text-xs text-cyan-400">
						<IconBuildingBank size={16} />
						<span>Transferencias</span>
					</div>
					<p class="mt-1 text-base font-bold text-brand-text-primary">
						S/ {sesion.total_ventas_transferencia.toFixed(2)}
					</p>
				</div>
			</div>
		</div>

		<!-- Desglose de Cuadre del Cajón Físico (Efectivo) -->
		<div class="rounded-md border border-brand-border bg-brand-bg-primary p-3">
			<span class="mb-2 block text-xs font-bold text-brand-text-secondary uppercase">
				Cálculo de Efectivo Físico Esperado en Cajón
			</span>
			<div class="space-y-1.5 text-xs">
				<div class="flex justify-between">
					<span class="text-brand-text-secondary">(+) Fondo inicial de apertura:</span>
					<span class="font-medium text-brand-text-primary"
						>S/ {sesion.monto_apertura.toFixed(2)}</span
					>
				</div>
				<div class="flex justify-between">
					<span class="text-brand-text-secondary">(+) Ventas cobradas en efectivo:</span>
					<span class="font-medium text-emerald-400"
						>+ S/ {sesion.total_ventas_efectivo.toFixed(2)}</span
					>
				</div>
				{#if sesion.total_ingresos_manuales > 0}
					<div class="flex justify-between">
						<span class="text-brand-text-secondary">(+) Ingresos manuales / cambio extra:</span>
						<span class="font-medium text-emerald-400"
							>+ S/ {sesion.total_ingresos_manuales.toFixed(2)}</span
						>
					</div>
				{/if}
				{#if sesion.total_egresos_manuales > 0}
					<div class="flex justify-between">
						<span class="text-brand-text-secondary">(-) Salidas de dinero / gastos menores:</span>
						<span class="font-bold text-brand-text-error"
							>- S/ {sesion.total_egresos_manuales.toFixed(2)}</span
						>
					</div>
				{/if}
				<div
					class="mt-2 flex items-center justify-between border-t border-brand-border pt-2 text-sm font-bold"
				>
					<span class="text-brand-text-primary">Total Efectivo Esperado:</span>
					<span class="text-base text-emerald-400">S/ {efectivoEsperado.toFixed(2)}</span>
				</div>
			</div>
		</div>

		<!-- Formulario de Conteo Real y Arqueo -->
		<div class="grid grid-cols-2 items-end gap-3">
			<div>
				<NumberInput
					id="montoContado"
					label="Efectivo Físico Contado (S/)"
					bind:value={montoContado}
					min={0}
					step={0.5}
				/>
			</div>

			<!-- Visualización de la diferencia en tiempo real -->
			<Input
				id="resultadoArqueo"
				label="Resultado del Arqueo"
				value={resultadoArqueoTexto}
				disabled
				class={resultadoArqueoClass}
			/>
		</div>

		<div>
			<Input
				id="notaCierre"
				label="Observaciones o Notas de Cierre (Opcional)"
				placeholder="Ej. Cuadre verificado con vouchers de POS Izipay lote #124"
				bind:value={notaCierre}
			/>
		</div>

		{#if error}
			<div class="flex items-end gap-1 px-3 py-2 text-xs text-brand-text-error">
				<IconX size={14} />
				{error}
			</div>
		{/if}

		<div class="flex items-center justify-end gap-2 border-t border-brand-border pt-3">
			<Button variant="outline" onclick={onClose} disabled={cargando}>
				{#snippet children()}
					Cancelar
				{/snippet}
			</Button>

			<Button variant="primary" onclick={handleCerrar} disabled={cargando || !tieneMontoIngresado}>
				{#snippet children()}
					<IconLock size={16} />
					<span>{cargando ? 'Cerrando...' : 'Confirmar'}</span>
				{/snippet}
			</Button>
		</div>
	</div>
</Modal>
