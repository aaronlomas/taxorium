<script lang="ts">
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import InputTextarea from '$lib/components/core/primitives/forms/InputTextarea.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import { confirm as tauriConfirm } from '@tauri-apps/plugin-dialog';
	import { invoke } from '@tauri-apps/api/core';
	import { get } from 'svelte/store';
	import { tenantStore } from '$lib/features/tenant';
	import { readFile } from '@tauri-apps/plugin-fs';
	import { configLocalClient } from '$lib/integrations/tauri/deviceConfig';
	import { taxoLog } from '$lib/features/taxoLog';
	import type { Voucher } from '$lib/features/vouchers';

	type AnulacionStep = 'motivo' | 'resultado';

	interface Anulacion {
		tipo: string;
		motivo: string;
		id_baja: string | null;
		ticket: string | null;
		codigo_cdr: string | null;
	}

	interface BajaPendiente {
		ticket: string;
		idBaja: string;
	}

	interface ResultadoBaja {
		ticket: string;
		id_baja: string;
		codigo: string;
		descripcion: string;
		pendiente: boolean;
	}

	interface ResultadoAnulacion {
		ok: boolean;
		mensaje: string;
		pendiente?: boolean;
		reintentable?: boolean;
	}

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		voucher: Voucher | null;
		onSuccess?: () => void;
		onSwitchToNotaCredito?: () => void;
	}

	let {
		isOpen = $bindable(false),
		onClose,
		voucher,
		onSuccess,
		onSwitchToNotaCredito
	}: Props = $props();

	let step = $state<AnulacionStep>('motivo');
	let motivo = $state('');
	let motivoError = $state('');
	let resultado = $state<ResultadoAnulacion | null>(null);
	let cargando = $state(false);
	let consultando = $state(false);
	let bajaPendiente = $state<BajaPendiente | null>(null);

	$effect(() => {
		if (isOpen) {
			step = 'motivo';
			motivo = '';
			motivoError = '';
			resultado = null;
			cargando = false;
			consultando = false;
			bajaPendiente = null;
			void cargarBajaPendiente();
		}
	});

	function esNotaVenta(): boolean {
		const num = voucher?.numero_comprobante?.toUpperCase() ?? '';
		return num.startsWith('NV') || num.startsWith('N');
	}

	/** Busca una Comunicación de Baja enviada que SUNAT aún no confirmó. */
	async function cargarBajaPendiente() {
		if (!voucher || esNotaVenta()) {
			bajaPendiente = null;
			return;
		}

		try {
			const anulacion = await invoke<Anulacion | null>('obtener_anulacion_voucher', {
				voucherId: voucher.id
			});

			if (anulacion?.tipo === 'baja' && anulacion.ticket && !anulacion.codigo_cdr) {
				bajaPendiente = { ticket: anulacion.ticket, idBaja: anulacion.id_baja ?? '' };
			} else {
				bajaPendiente = null;
			}
		} catch {
			bajaPendiente = null;
		}
	}

	/** Credenciales SOL y ambiente para hablar con SUNAT. */
	function datosEmpresa() {
		const tenant = get(tenantStore).tenant;
		if (!tenant || !tenant.ruc || !tenant.usuario_sol || !tenant.clave_sol) {
			throw new Error('Faltan las credenciales SOL de la empresa.');
		}

		return {
			ruc: tenant.ruc,
			usuario_sol: tenant.usuario_sol,
			clave_sol: tenant.clave_sol,
			ambiente: 'beta',
			razon_social: tenant.razon_social ?? ''
		};
	}

	/**
	 * Error de SUNAT que no significa rechazo: el servicio no recibió el archivo
	 * (por ejemplo el 0135 "No se pudo encolar el pedido") y admite reintento.
	 */
	function esErrorTransitorioSunat(mensaje: string): boolean {
		const m = mensaje.toLowerCase();
		return (
			m.includes('no se pudo encolar el pedido') ||
			m.includes('0135') ||
			m.includes('error de red') ||
			m.includes('timed out') ||
			m.includes('tiempo de espera') ||
			m.includes('connection')
		);
	}

	async function confirmarAnulacion() {
		if (!voucher) return;
		if (!motivo.trim()) {
			motivoError = 'El motivo es obligatorio.';
			return;
		}
		motivoError = '';
		cargando = true;
		resultado = null;

		try {
			if (esNotaVenta()) {
				await invoke('anular_voucher', {
					payload: {
						voucher_id: voucher.id,
						motivo: motivo.trim()
					}
				});
				resultado = {
					ok: true,
					mensaje: 'Nota de Venta anulada exitosamente en el sistema.'
				};
				taxoLog.info(`Nota de venta ${voucher.numero_comprobante} anulada`, 'ventas');
				onSuccess?.();
				return;
			}

			const datos = datosEmpresa();
			const tenant = get(tenantStore).tenant;

			// Leer certificado desde config local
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
			if (!certPath) throw new Error('La empresa no tiene un certificado configurado.');

			const p12Bytes = await readFile(certPath);

			// Enviar Comunicación de Baja (VoidedDocuments) ante SUNAT
			const correlativoBaja = Math.floor(Date.now() / 1000) % 99999;
			const res = await invoke<ResultadoBaja>('enviar_baja_sunat', {
				payload: {
					ruc: datos.ruc,
					usuario_sol: datos.usuario_sol,
					clave_sol: datos.clave_sol,
					client_id: (tenant as any)?.sunat_client_id || '',
					client_secret: (tenant as any)?.sunat_client_secret || '',
					ambiente: datos.ambiente,
					p12_bytes: Array.from(p12Bytes),
					p12_password: p12Password,
					voucher_id: voucher.id,
					motivo: motivo.trim(),
					emisor_razon_social: datos.razon_social,
					correlativo_baja: correlativoBaja
				}
			});

			if (res.pendiente) {
				bajaPendiente = { ticket: res.ticket, idBaja: res.id_baja };
				resultado = {
					ok: false,
					pendiente: true,
					mensaje: `SUNAT recibió la baja ${res.id_baja} (ticket ${res.ticket}), pero todavía no la confirma. No la reenvíes: consulta el estado del ticket en unos minutos. ${res.descripcion}`
				};
				taxoLog.warn(
					`Baja ${voucher.numero_comprobante} pendiente en SUNAT (ticket ${res.ticket})`,
					'ventas'
				);
			} else {
				bajaPendiente = null;
				const aceptado = res.codigo === '0';
				resultado = {
					ok: aceptado,
					mensaje: aceptado
						? `SUNAT aceptó la Comunicación de Baja ${res.id_baja}. Ticket: ${res.ticket}. ${res.descripcion}`
						: `SUNAT procesó la baja (código ${res.codigo}): ${res.descripcion}`
				};
				if (aceptado) {
					taxoLog.info(
						`Comprobante ${voucher.numero_comprobante} anulado (SUNAT aceptó baja)`,
						'ventas'
					);
				} else {
					taxoLog.warn(
						`Baja de ${voucher.numero_comprobante} procesada con código ${res.codigo}`,
						'ventas'
					);
				}
				onSuccess?.();
			}
		} catch (e) {
			const msg = e instanceof Error ? e.message : typeof e === 'string' ? e : JSON.stringify(e);
			const transitorio = esErrorTransitorioSunat(msg);

			resultado = {
				ok: false,
				reintentable: transitorio,
				mensaje: transitorio
					? 'SUNAT no pudo recibir la solicitud (código 0135: servicio no disponible). El comprobante sigue aceptado y no perdió su número. Espera unos minutos y reintenta; no emitas otro comprobante.'
					: `Error al anular ante SUNAT: ${msg}`
			};
			taxoLog.error(
				`Error al anular ${voucher.numero_comprobante}: ${transitorio ? 'SUNAT no disponible (0135)' : msg}`,
				'ventas'
			);
		} finally {
			cargando = false;
			step = 'resultado';
		}

		// Si el envío falló por saturación o la consulta se cortó, puede haber
		// quedado un ticket pendiente que conviene mostrar.
		await cargarBajaPendiente();
	}

	/** Reintenta el envío conservando el motivo ya escrito. */
	function reintentar() {
		resultado = null;
		step = 'motivo';
		void confirmarAnulacion();
	}

	/** Consulta el ticket de una baja ya enviada, sin reenviarla. */
	async function consultarEstado() {
		if (!voucher) return;
		consultando = true;

		try {
			const datos = datosEmpresa();
			const res = await invoke<ResultadoBaja>('consultar_baja_sunat', {
				payload: {
					ruc: datos.ruc,
					usuario_sol: datos.usuario_sol,
					clave_sol: datos.clave_sol,
					ambiente: datos.ambiente,
					voucher_id: voucher.id
				}
			});

			if (res.pendiente) {
				bajaPendiente = { ticket: res.ticket, idBaja: res.id_baja };
				resultado = {
					ok: false,
					pendiente: true,
					mensaje: `SUNAT todavía está procesando la baja ${res.id_baja} (ticket ${res.ticket}). ${res.descripcion}`
				};
				taxoLog.warn(
					`Baja ${voucher.numero_comprobante} sigue pendiente en SUNAT (ticket ${res.ticket})`,
					'ventas'
				);
			} else {
				bajaPendiente = null;
				const aceptado = res.codigo === '0';
				resultado = {
					ok: aceptado,
					mensaje: aceptado
						? `SUNAT confirmó la baja. ${res.descripcion}`
						: `SUNAT rechazó la baja (código ${res.codigo}): ${res.descripcion}`
				};
				if (aceptado) {
					taxoLog.info(`Baja confirmada por SUNAT: ${voucher.numero_comprobante}`, 'ventas');
				} else {
					taxoLog.error(
						`SUNAT rechazó la baja de ${voucher.numero_comprobante} (código ${res.codigo})`,
						'ventas'
					);
				}
				onSuccess?.();
			}
		} catch (e) {
			const msg = e instanceof Error ? e.message : typeof e === 'string' ? e : JSON.stringify(e);
			resultado = { ok: false, mensaje: `No se pudo consultar la baja: ${msg}` };
			taxoLog.error(`No se pudo consultar baja de ${voucher.numero_comprobante}: ${msg}`, 'ventas');
		} finally {
			consultando = false;
			step = 'resultado';
		}
	}

	/** Descarta una baja pendiente que SUNAT ya no procesará (ticket vencido). */
	async function descartarBaja() {
		if (!voucher) return;

		const confirmado = await tauriConfirm(
			'¿Descartar la baja pendiente? Hazlo solo si SUNAT ya no procesará ese ticket. Después podrás enviar la baja de nuevo.',
			{ title: 'Descartar baja pendiente', kind: 'warning' }
		);
		if (!confirmado) return;

		try {
			await invoke('descartar_baja_pendiente', { voucherId: voucher.id });
			bajaPendiente = null;
			taxoLog.warn(`Baja pendiente descartada para ${voucher.numero_comprobante}`, 'ventas');
		} catch (e) {
			const msg = e instanceof Error ? e.message : typeof e === 'string' ? e : JSON.stringify(e);
			resultado = { ok: false, mensaje: `No se pudo descartar la baja: ${msg}` };
			taxoLog.error(`No se pudo descartar baja de ${voucher.numero_comprobante}: ${msg}`, 'ventas');
			step = 'resultado';
		}
	}
</script>

<Modal
	bind:isOpen
	{onClose}
	title={step === 'motivo' ? 'Anular Comprobante' : 'Resultado de Anulación'}
	closable={!cargando}
>
	<div class="w-120 p-4">
		{#if step === 'motivo'}
			<!-- Paso 1: Ingresar motivo -->
			<div
				class="mb-3 rounded-sm border border-rose-500/30 bg-rose-950/30 px-3 py-2 text-xs text-rose-300"
			>
				<strong>Atención:</strong> La anulación marcará el comprobante como anulado en el sistema.
				Ante SUNAT deberá gestionar una <strong>Comunicación de Baja</strong> (dentro de los 7 días)
				o una <strong>Nota de Crédito</strong> según el tipo de comprobante.
			</div>

			{#if voucher}
				{@const esBoleta = voucher.numero_comprobante?.startsWith('B')}
				<p class="mb-3 text-sm text-brand-text-secondary">
					Comprobante: <span class="font-semibold text-brand-text-primary"
						>{voucher.numero_comprobante}</span
					>
				</p>
				{#if esBoleta}
					<div
						class="mb-3 rounded-sm border border-amber-500/40 bg-amber-950/30 p-3 text-xs text-amber-300"
					>
						<p class="mb-1 font-semibold">⚠ Boleta de Venta Electrónica:</p>
						<p class="mb-2 opacity-90">
							SUNAT exige emitir una <strong>Nota de Crédito electrónica</strong> para anular boletas
							aceptadas. La Comunicación de Baja (VoidedDocuments) no es admitida por SUNAT para boletas.
						</p>
						{#if onSwitchToNotaCredito}
							<button
								type="button"
								class="rounded-sm border border-amber-500/40 bg-amber-500/20 px-3 py-1 font-medium text-amber-200 transition-colors hover:bg-amber-500/30"
								onclick={() => {
									onClose();
									onSwitchToNotaCredito?.();
								}}
							>
								→ Ir a Emitir Nota de Crédito
							</button>
						{/if}
					</div>
				{/if}
			{/if}

			{#if bajaPendiente}
				<div
					class="mb-3 rounded-sm border border-amber-500/40 bg-amber-950/30 p-3 text-xs text-amber-300"
				>
					<p class="mb-1 font-semibold">Baja pendiente de confirmación</p>
					<p class="mb-1 opacity-90">
						Ya se envió la Comunicación de Baja {bajaPendiente.idBaja} con el ticket
						<span class="font-mono">{bajaPendiente.ticket}</span>, pero SUNAT todavía no la
						confirma.
					</p>
					<p class="mb-2 opacity-90">No la reenvíes: consulta el estado del ticket.</p>
					<div class="flex flex-wrap gap-2">
						<Button
							size="sm"
							variant="secondary"
							onclick={consultarEstado}
							disabled={consultando || cargando}
						>
							{consultando ? 'Consultando...' : 'Consultar estado'}
						</Button>
						<Button
							size="sm"
							variant="outline"
							onclick={descartarBaja}
							disabled={consultando || cargando}
						>
							Descartar baja pendiente
						</Button>
					</div>
				</div>
			{/if}

			<InputTextarea
				label="Motivo de anulación"
				bind:value={motivo}
				error={motivoError}
				placeholder="Describa el motivo de la anulación..."
				rows={4}
				required
				disabled={cargando || !!bajaPendiente}
			/>

			<div class="mt-4 flex items-center justify-end gap-2">
				<Button type="button" onclick={onClose} disabled={cargando} variant="outline">
					Cancelar
				</Button>
				<Button
					onclick={confirmarAnulacion}
					disabled={cargando || !!bajaPendiente}
					variant="danger"
				>
					{#if cargando}
						<span
							class="inline-block size-3.5 animate-spin rounded-full border-2 border-rose-400 border-t-transparent"
						></span>
						Procesando...
					{:else}
						Confirmar Anulación
					{/if}
				</Button>
			</div>
		{:else if step === 'resultado' && resultado}
			<!-- Paso 2: Mostrar resultado -->
			<div
				class="mb-4 rounded-sm border px-3 py-3 text-sm {resultado.ok
					? 'border-emerald-500/30 bg-emerald-950/30 text-emerald-300'
					: resultado.pendiente
						? 'border-amber-500/40 bg-amber-950/30 text-amber-300'
						: 'border-red-500/30 bg-red-950/30 text-red-300'}"
			>
				<p class="font-semibold">
					{#if resultado.ok}
						Anulación registrada
					{:else if resultado.pendiente}
						Baja en proceso
					{:else}
						Error
					{/if}
				</p>
				<p class="mt-1 text-xs opacity-90">{resultado.mensaje}</p>
			</div>

			<div class="flex justify-end gap-2">
				{#if resultado.pendiente}
					<Button
						type="button"
						onclick={consultarEstado}
						variant="secondary"
						disabled={consultando}
					>
						{consultando ? 'Consultando...' : 'Consultar de nuevo'}
					</Button>
				{:else if resultado.reintentable}
					<Button type="button" onclick={reintentar} variant="danger" disabled={cargando}>
						Reintentar
					</Button>
				{/if}
				<Button
					type="button"
					onclick={onClose}
					variant="outline"
					disabled={cargando || consultando}
				>
					Aceptar
				</Button>
			</div>
		{/if}
	</div>
</Modal>
