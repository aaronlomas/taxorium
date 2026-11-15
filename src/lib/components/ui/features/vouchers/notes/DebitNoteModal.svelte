<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import InputTextarea from '$lib/components/core/primitives/forms/InputTextarea.svelte';
	import NumberInput from '$lib/components/core/primitives/forms/Number.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { onMount } from 'svelte';
	import { get } from 'svelte/store';
	import { tenantStore } from '$lib/features/tenant';
	import { catalogoStore, seriesOptionsPorTipo } from '$lib/features/catalogos';
	import { readFile } from '@tauri-apps/plugin-fs';
	import { configLocalClient } from '$lib/integrations/tauri/deviceConfig';
	import type { Voucher } from '$lib/features/vouchers';
	import { formatFecha } from '../state/voucherContext';
	import { MOTIVOS_NOTA_DEBITO, type ResumenNotaDebito } from './types';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		voucher: Voucher | null;
		onSuccess?: () => void;
	}

	let { isOpen = $bindable(false), onClose, voucher, onSuccess }: Props = $props();

	type Step = 'form' | 'resultado';
	let step = $state<Step>('form');
	let serieNota = $state('BD01');
	let tipoNota = $state('01');
	let motivo = $state('');
	let motivoError = $state('');
	let montoAjuste = $state<number>(0);
	let cargando = $state(false);
	let resultado = $state<{ ok: boolean; mensaje: string; nota?: string } | null>(null);

	const esBoleta = $derived(voucher?.numero_comprobante?.startsWith('B') ?? true);

	// Series de notas de débito configuradas en Configuración > Series (tipo '08')
	const opcionesSerieNota = $derived(
		$seriesOptionsPorTipo('08').filter((opcion) =>
			esBoleta ? opcion.value.startsWith('B') : opcion.value.startsWith('F')
		)
	);

	onMount(() => {
		catalogoStore.load();
	});

	$effect(() => {
		if (isOpen && voucher) {
			step = 'form';
			serieNota = voucher.numero_comprobante?.startsWith('B') ? 'BD01' : 'FD01';
			tipoNota = '01';
			motivo = 'Intereses por mora';
			motivoError = '';
			montoAjuste = 0;
			resultado = null;
			cargando = false;
		}
	});

	$effect(() => {
		if (!isOpen || !voucher) return;
		const disponibles = opcionesSerieNota;
		if (disponibles.length > 0 && !disponibles.some((opcion) => opcion.value === serieNota)) {
			serieNota = disponibles[0].value;
		}
	});

	let prevTipoNota = $state('01');
	$effect(() => {
		if (isOpen && tipoNota !== prevTipoNota) {
			prevTipoNota = tipoNota;
			const defaultLabel = MOTIVOS_NOTA_DEBITO.find((m) => m.value === tipoNota)?.label;
			if (defaultLabel) {
				motivo = defaultLabel.replace(/^\d+\s*-\s*/, '');
			}
		}
	});

	async function confirmarEmision() {
		if (!voucher) return;
		if (!motivo.trim()) {
			motivoError = 'El motivo o sustento de la nota de débito es obligatorio.';
			return;
		}
		motivoError = '';
		cargando = true;

		try {
			const tenant = get(tenantStore).tenant;
			if (!tenant || !tenant.ruc || !tenant.usuario_sol || !tenant.clave_sol) {
				throw new Error('Faltan configurar las credenciales SOL de la empresa en Ajustes.');
			}

			let certPath: string;
			let p12Password: string;
			try {
				const cfg = await configLocalClient.getAll();
				certPath = cfg.certificado_path ?? tenant?.certificado_path ?? '';
				p12Password = cfg.clave_cert ?? localStorage.getItem('taxorium_cert_pwd') ?? '';
			} catch {
				certPath = tenant?.certificado_path ?? '';
				p12Password = localStorage.getItem('taxorium_cert_pwd') ?? '';
			}
			if (!certPath) {
				throw new Error('La empresa no tiene un certificado digital (.p12) configurado.');
			}

			const p12Bytes = await readFile(certPath);

			const res = await invoke<ResumenNotaDebito>('emitir_nota_debito', {
				payload: {
					ruc: tenant.ruc,
					usuario_sol: tenant.usuario_sol,
					clave_sol: tenant.clave_sol,
					client_id: (tenant as any).sunat_client_id || '',
					client_secret: (tenant as any).sunat_client_secret || '',
					ambiente: 'beta',
					p12_bytes: Array.from(p12Bytes),
					p12_password: p12Password,
					voucher_id: voucher.id,
					serie_nota: serieNota.trim().toUpperCase(),
					tipo_nota: tipoNota,
					motivo: motivo.trim(),
					monto: montoAjuste > 0 ? montoAjuste : undefined,
					emisor_razon_social: tenant.razon_social
				}
			});

			resultado = {
				ok: true,
				nota: res.numero_nota,
				mensaje: `SUNAT aceptó la Nota de Débito ${res.numero_nota} (Código ${res.codigo}). ${res.descripcion}. El comprobante referenciado es ${voucher.numero_comprobante}.`
			};

			onSuccess?.();
		} catch (e) {
			const msg = e instanceof Error ? e.message : typeof e === 'string' ? e : JSON.stringify(e);
			resultado = {
				ok: false,
				mensaje: `Error al emitir Nota de Débito ante SUNAT: ${msg}`
			};
		} finally {
			cargando = false;
			step = 'resultado';
		}
	}
</script>

<Modal
	bind:isOpen
	{onClose}
	title={step === 'form' ? 'Emitir Nota de Débito Electrónica' : 'Resultado de Emisión'}
	closable={!cargando}
>
	<div class="w-130 p-4">
		{#if step === 'form'}
			<!-- Banner informativo SUNAT -->
			<div
				class="mb-4 rounded-sm border border-amber-500/30 bg-amber-950/30 px-3 py-2 text-xs text-amber-300"
			>
				<strong>Normativa SUNAT (UBL 2.1 - Catálogo 10):</strong> La Nota de Débito se emite para
				recuperar costos, penalidades o intereses por mora respecto a una Factura o Boleta de Venta
				previamente aceptada por SUNAT.
			</div>

			{#if voucher}
				<!-- Resumen del Comprobante Referenciado -->
				<div class="mb-4 rounded-sm border border-brand-border bg-brand-bg-secondary p-3 text-xs">
					<div class="grid grid-cols-2 gap-2 text-brand-text-secondary">
						<div>
							<span class="text-brand-text-muted">Comprobante referenciado:</span>
							<p class="font-semibold text-brand-text-primary">
								{voucher.numero_comprobante} ({esBoleta ? 'Boleta de Venta' : 'Factura'})
							</p>
						</div>
						<div>
							<span class="text-brand-text-muted">Fecha de emisión original:</span>
							<p class="font-semibold text-brand-text-primary">
								{formatFecha(voucher.fecha_de_emision)}
							</p>
						</div>
						<div>
							<span class="text-brand-text-muted">Cliente:</span>
							<p class="font-semibold text-brand-text-primary">{voucher.cliente}</p>
						</div>
						<div>
							<span class="text-brand-text-muted">Total original:</span>
							<p class="font-semibold text-emerald-400">
								{voucher.moneda === 'USD' ? '$' : 'S/.'}
								{voucher.total.toFixed(2)}
							</p>
						</div>
					</div>
				</div>
			{/if}

			<div class="space-y-3">
				<div class="grid grid-cols-2 gap-3">
					<Select
						label="Serie de la Nota de Débito"
						bind:value={serieNota}
						options={opcionesSerieNota}
						disabled={cargando}
						placeholder={esBoleta ? 'BD01' : 'FD01'}
					/>

					<Select
						label="Tipo de Nota (Catálogo 10 SUNAT)"
						bind:value={tipoNota}
						options={MOTIVOS_NOTA_DEBITO}
						disabled={cargando}
					/>
				</div>

				<div>
					<NumberInput
						label="Monto de ajuste / incremento (Opcional, S/ con IGV)"
						bind:value={montoAjuste}
						disabled={cargando}
						min={0}
						step={0.1}
					/>
				</div>

				<InputTextarea
					label="Motivo / Sustento de la Nota de Débito"
					bind:value={motivo}
					error={motivoError}
					placeholder="Ej: Cobro de penalidades por incumplimiento contractual según cláusula 5..."
					rows={3}
					required
					disabled={cargando}
				/>
			</div>

			<div class="mt-5 flex items-center justify-end gap-2 border-t border-brand-border pt-4">
				<Button type="button" onclick={onClose} disabled={cargando} variant="outline">
					Cancelar
				</Button>
				<Button onclick={confirmarEmision} disabled={cargando} variant="primary">
					{#if cargando}
						<span
							class="inline-block size-3.5 animate-spin rounded-full border-2 border-white border-t-transparent"
						></span>
						Firmando y enviando a SUNAT...
					{:else}
						Emitir Nota de Débito a SUNAT
					{/if}
				</Button>
			</div>
		{:else if step === 'resultado' && resultado}
			<!-- Paso 2: Resultado -->
			<div
				class="mb-4 rounded-sm border px-3 py-3 text-sm {resultado.ok
					? 'border-emerald-500/30 bg-emerald-950/30 text-emerald-300'
					: 'border-red-500/30 bg-red-950/30 text-red-300'}"
			>
				<p class="font-semibold">
					{resultado.ok ? 'Nota de Débito Aceptada' : 'Error al emitir'}
				</p>
				<p class="mt-1 text-xs opacity-90">{resultado.mensaje}</p>
			</div>

			<div class="flex justify-end">
				<Button type="button" onclick={onClose} variant="outline">
					Cerrar
				</Button>
			</div>
		{/if}
	</div>
</Modal>
