<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { confirm as tauriConfirm } from '@tauri-apps/plugin-dialog';
	import {
		IconArrowsExchange,
		IconCashRegister,
		IconDeviceDesktop,
		IconEdit,
		IconNetwork,
		IconPlus,
		IconServer,
		IconTrash
	} from '@tabler/icons-svelte';

	import Table, { row, cell, headCell } from '$lib/components/core/primitives/data/Table.svelte';
	import { Hint } from '$lib/components/core/primitives/feedback';
	import Modal from '$lib/components/core/primitives/feedback/Modal.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';

	import { cajasStore, type CajaTerminal } from '$lib/features/cash';
	import { configStore } from '$lib/integrations/tauri/nodeConfig';
	import { taxoLog } from '$lib/features/taxoLog';
	import { obtenerIpsLocales, probarServidor } from '$lib/core/red/nodos';

	// IPv4 o nombre de host con puerto opcional. Sin esquema (http://).
	const IP_PATTERN = /^[a-zA-Z0-9]([a-zA-Z0-9.-]*[a-zA-Z0-9])?(:[0-9]{1,5})?$/;

	let cajas = $derived($cajasStore);

	let formOpen = $state(false);
	let editing = $state<CajaTerminal | null>(null);
	let nombre = $state('');
	let ip = $state('');
	let guardando = $state(false);
	let errorForm = $state('');

	let deleteOpen = $state(false);
	let deleteTarget = $state<CajaTerminal | null>(null);
	let eliminando = $state(false);
	let errorDelete = $state('');

	let ipNodo = $state('');
	let ipsLocales = $state<string[]>([]);

	let rol = $derived($configStore.role);

	// Código de acceso compartido de la red. El servidor lo muestra y las
	// cajas lo guardan para autenticar cada petición.
	let tokenNodo = $state('');
	let mostrandoToken = $state(false);
	let guardandoToken = $state(false);
	let mensajeToken = $state('');
	let errorToken = $state('');

	$effect(() => {
		tokenNodo = $configStore.api_token ?? '';
	});

	async function copiarToken() {
		const token = $configStore.api_token;
		if (!token) return;
		try {
			await navigator.clipboard.writeText(token);
			mensajeToken = 'Código copiado al portapapeles.';
			errorToken = '';
			taxoLog.info('Código de acceso de la red copiado', 'red');
		} catch {
			errorToken = 'No se pudo copiar. Selecciónelo y cópielo manualmente.';
		}
	}

	async function regenerarToken() {
		const confirmado = await tauriConfirm(
			'Si regenera el código, las cajas dejarán de conectar hasta que ingrese el nuevo código. ¿Continuar?',
			{ title: 'Taxorium', kind: 'warning' }
		);
		if (!confirmado) return;

		guardandoToken = true;
		mensajeToken = '';
		errorToken = '';
		try {
			await configStore.regenerarToken();
			mensajeToken = 'Código regenerado. Actualícelo en cada caja.';
			taxoLog.info('Código de acceso de la red regenerado', 'red');
		} catch {
			errorToken = 'No se pudo regenerar el código de acceso.';
		} finally {
			guardandoToken = false;
		}
	}

	async function guardarTokenCliente() {
		const servidor = $configStore.server_ip;
		if (!servidor) {
			errorToken = 'Primero configure la dirección del servidor principal.';
			return;
		}
		if (!tokenNodo.trim()) {
			errorToken = 'Ingrese el código de acceso.';
			return;
		}

		guardandoToken = true;
		mensajeToken = '';
		errorToken = '';
		try {
			const resultado = await probarServidor(servidor, tokenNodo);
			if (!resultado.ok) {
				errorToken = resultado.mensaje;
				return;
			}
			await configStore.setConfig('client', servidor, tokenNodo);
			mensajeToken = 'Código guardado. Esta caja ya puede conectarse.';
			taxoLog.info('Código de acceso de la caja actualizado', 'red');
		} catch {
			errorToken = 'No se pudo guardar el código de acceso.';
		} finally {
			guardandoToken = false;
		}
	}

	onMount(() => {
		cajasStore.load();
		void obtenerIpsLocales().then((ips) => (ipsLocales = ips));
	});

	// Resuelve la dirección del nodo actual: IP local en el servidor o la del
	// servidor remoto cuando este equipo es una terminal cliente.
	$effect(() => {
		const rolActual = $configStore.role;
		const servidor = $configStore.server_ip;

		if (rolActual === 'client') {
			ipNodo = servidor ?? '';
			return;
		}
		if (rolActual !== 'server') {
			ipNodo = '';
			return;
		}

		let vivo = true;
		invoke<string>('get_local_ip')
			.then((direccion) => {
				if (vivo) ipNodo = direccion;
			})
			.catch((e) => {
				console.error('No se pudo obtener la IP local:', e);
				if (vivo) ipNodo = '';
			});

		return () => {
			vivo = false;
		};
	});

	function etiquetaRol(role: string | null): string {
		if (role === 'server') return 'Servidor principal';
		if (role === 'client') return 'Terminal cliente';
		return 'Nodo sin configurar';
	}

	function hostDe(valor: string): string {
		return valor.split(':')[0].trim().toLowerCase();
	}

	function esEquipoActual(caja: CajaTerminal): boolean {
		if (rol !== 'server' || !caja.ip || !ipNodo) return false;
		return hostDe(caja.ip) === hostDe(ipNodo);
	}

	function validarIp(valor: string): string {
		const limpio = valor.trim();
		if (!limpio) return '';
		if (!IP_PATTERN.test(limpio)) {
			return 'Use una IP o dominio válido, por ejemplo 192.168.1.50 o caja-2.local.';
		}
		const puerto = limpio.split(':')[1];
		if (puerto) {
			const numero = Number(puerto);
			if (!Number.isInteger(numero) || numero < 1 || numero > 65535) {
				return 'El puerto debe estar entre 1 y 65535.';
			}
		}
		return '';
	}

	function abrirNueva() {
		editing = null;
		nombre = '';
		ip = '';
		errorForm = '';
		formOpen = true;
	}

	function abrirEdicion(caja: CajaTerminal) {
		editing = caja;
		nombre = caja.nombre;
		ip = caja.ip ?? '';
		errorForm = '';
		formOpen = true;
	}

	function cerrarForm() {
		formOpen = false;
		editing = null;
		errorForm = '';
	}

	async function guardar() {
		const nombreLimpio = nombre.trim();
		if (!nombreLimpio) {
			errorForm = 'El nombre de la caja no puede estar vacío.';
			return;
		}

		const errorIp = validarIp(ip);
		if (errorIp) {
			errorForm = errorIp;
			return;
		}

		const ipLimpia = ip.trim() || null;

		guardando = true;
		errorForm = '';
		try {
			if (editing) {
				await cajasStore.edit(editing.id, { nombre: nombreLimpio, ip: ipLimpia });
				taxoLog.info(`Caja '${nombreLimpio}' actualizada`, 'red');
			} else {
				await cajasStore.create(nombreLimpio, ipLimpia);
				taxoLog.info(`Caja '${nombreLimpio}' creada`, 'red');
			}
			cerrarForm();
		} catch (err: any) {
			const msg = typeof err === 'string' ? err : (err?.message ?? 'No se pudo guardar la caja');
			errorForm = msg;
			taxoLog.error(msg, 'red');
		} finally {
			guardando = false;
		}
	}

	function pedirEliminar(caja: CajaTerminal) {
		deleteTarget = caja;
		errorDelete = '';
		deleteOpen = true;
	}

	function cerrarEliminar() {
		deleteOpen = false;
		deleteTarget = null;
		errorDelete = '';
	}

	async function confirmarEliminar() {
		if (!deleteTarget) return;

		eliminando = true;
		errorDelete = '';
		try {
			await cajasStore.remove(deleteTarget.id);
			taxoLog.info(`Caja '${deleteTarget.nombre}' eliminada`, 'red');
			cerrarEliminar();
		} catch (err: any) {
			const msg = typeof err === 'string' ? err : (err?.message ?? 'No se pudo eliminar la caja');
			errorDelete = msg;
			taxoLog.error(msg, 'red');
		} finally {
			eliminando = false;
		}
	}
</script>

<div class="flex flex-col gap-2 text-sm text-brand-text-primary">
	<div class="flex flex-wrap items-center justify-between gap-2">
		<div>
			<h1 class="font-bold text-brand-text-secondary">RED Y PUNTOS DE VENTA</h1>
			<p class="text-xs text-brand-text-secondary">
				Cajas, dominios e IP asignadas a cada puesto de la red local.
			</p>
		</div>
		<Button type="button" variant="outline" size="sm" double onclick={abrirNueva}>
			<IconPlus size={14} />
			Nueva caja
		</Button>
	</div>

	{#if rol === 'server'}
		<div class="rounded-md border border-brand-border bg-brand-bg-secondary p-3">
			<p class="text-xs text-brand-text-secondary">
				Configure cada caja con la dirección IP del equipo donde se instalará. Luego, en esa caja,
				elija la opción <span class="text-brand-text-primary">Caja / Terminal</span> e ingrese la
				dirección de este equipo (<span class="font-mono text-brand-text-primary"
					>{ipNodo || 'este servidor'}</span
				>).
			</p>
			{#if ipsLocales.length > 0}
				<p class="mt-1 text-xs text-brand-text-secondary">
					Direcciones de este equipo en la red:
					<span class="font-mono text-brand-text-primary">{ipsLocales.join(', ')}</span>
				</p>
			{/if}
		</div>
	{/if}
	<div class="grid gap-2 sm:grid-cols-2">
		<div
			class="flex items-center gap-3 rounded-md border border-brand-border bg-brand-bg-primary p-3"
		>
			<div class="rounded-md bg-brand-bg-secondary p-2 text-brand-text-sky">
				{#if rol === 'server'}
					<IconServer size={20} />
				{:else}
					<IconDeviceDesktop size={20} />
				{/if}
			</div>
			<div class="flex min-w-0 flex-col">
				<span class="text-xs text-brand-text-secondary">Rol de este equipo</span>
				<span class="truncate font-semibold text-brand-text-primary">{etiquetaRol(rol)}</span>
			</div>
		</div>

		<div
			class="flex items-center gap-3 rounded-md border border-brand-border bg-brand-bg-primary p-3"
		>
			<div class="rounded-md bg-brand-bg-secondary p-2 text-brand-text-sky">
				<IconNetwork size={20} />
			</div>
			<div class="flex min-w-0 flex-col">
				<span class="text-xs text-brand-text-secondary">
					{rol === 'client' ? 'Servidor remoto' : 'IP de este equipo'}
				</span>
				<span class="truncate font-mono font-semibold text-brand-text-primary">
					{ipNodo || 'Sin asignar'}
				</span>
			</div>
		</div>
	</div>

	<div class="rounded-md border border-brand-border bg-brand-bg-primary p-3">
		<div class="flex flex-col gap-1">
			<span class="text-xs text-brand-text-secondary">Código de acceso a la red</span>
			{#if rol === 'server'}
				<div class="flex flex-wrap items-center gap-2">
					<span class="font-mono text-base font-semibold tracking-wider text-brand-text-primary">
						{mostrandoToken ? ($configStore.api_token ?? 'Sin generar') : '••••-••••-••••-••••'}
					</span>
					<Button
						type="button"
						variant="outline"
						size="sm"
						onclick={() => (mostrandoToken = !mostrandoToken)}
					>
						{mostrandoToken ? 'Ocultar' : 'Mostrar'}
					</Button>
					<Button
						type="button"
						variant="outline"
						size="sm"
						onclick={copiarToken}
						disabled={!$configStore.api_token}
					>
						Copiar
					</Button>
					<Button
						type="button"
						variant="outline"
						size="sm"
						onclick={regenerarToken}
						disabled={guardandoToken}
					>
						Regenerar
					</Button>
				</div>
				<span class="text-xs text-brand-text-secondary">
					Las cajas deben ingresar este código para conectarse. Compártalo solo con los equipos de
					la tienda.
				</span>
			{:else if rol === 'client'}
				<div class="flex flex-wrap items-center gap-2">
					<Input
						id="tokenCliente"
						bind:value={tokenNodo}
						placeholder="XXXX-XXXX-XXXX-XXXX"
						autocomplete="off"
					/>
					<Button
						type="button"
						variant="primary"
						size="sm"
						onclick={guardarTokenCliente}
						disabled={guardandoToken}
					>
						{guardandoToken ? 'Guardando...' : 'Guardar código'}
					</Button>
				</div>
				<span class="text-xs text-brand-text-secondary">
					Código que muestra el servidor principal en este mismo apartado. Sin él, esta caja no
					puede leer los datos.
				</span>
			{:else}
				<span class="text-xs text-brand-text-secondary">
					Configure primero el rol de este equipo.
				</span>
			{/if}
		</div>
		{#if mensajeToken}
			<p class="mt-2 text-xs text-emerald-400">{mensajeToken}</p>
		{/if}
		{#if errorToken}
			<p class="mt-2 text-xs text-red-400">{errorToken}</p>
		{/if}
	</div>

	<Table>
		{#snippet head()}
			<tr>
				{#snippet headCaja()}Caja / Puesto{/snippet}
				{@render headCell({ children: headCaja })}
				{#snippet headIp()}IP de la caja{/snippet}
				{@render headCell({ children: headIp })}
				{#snippet headEstado()}Estado{/snippet}
				{@render headCell({ children: headEstado })}
				{#snippet headAcciones()}Acciones{/snippet}
				{@render headCell({ children: headAcciones })}
			</tr>
		{/snippet}

		{#snippet body()}
			{#if cajas.length === 0}
				<tr>
					{#snippet emptyState()}
						No hay cajas configuradas. Cree una para habilitar un punto de venta.
					{/snippet}
					{@render cell({ colspan: 4, class: 'py-8 text-neutral-500', children: emptyState })}
				</tr>
			{:else}
				{#each cajas as caja (caja.id)}
					{#snippet rowData()}
						{#snippet cellCaja()}
							<span class="flex items-center justify-center gap-1.5">
								<IconCashRegister size={14} class="text-brand-text-secondary" />
								<span class="font-mono font-semibold">{caja.nombre}</span>
							</span>
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellCaja })}

						{#snippet cellIp()}
							{#if caja.ip}
								<span class="inline-flex items-center gap-1.5 font-mono text-xs">
									<IconNetwork size={14} class="text-emerald-400" />
									{caja.ip}
								</span>
							{:else}
								<Hint text="Edite la caja para asignarle una IP o dominio">
									{#snippet children()}
										<span
											class="inline-flex cursor-help items-center gap-1.5 text-xs text-neutral-500"
										>
											<IconArrowsExchange size={14} />
											Sin asignar
										</span>
									{/snippet}
								</Hint>
							{/if}
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellIp })}

						{#snippet cellEstado()}
							{#if esEquipoActual(caja)}
								<span class="rounded-sm bg-sky-500/15 px-2 py-0.5 text-xs text-sky-400">
									En este equipo
								</span>
							{:else}
								<span class="rounded-sm bg-emerald-500/15 px-2 py-0.5 text-xs text-emerald-400">
									Activa
								</span>
							{/if}
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellEstado })}

						{#snippet cellAcciones()}
							<div class="flex items-center justify-center gap-2">
								<Hint text="Editar nombre e IP del puesto">
									{#snippet children()}
										<button
											type="button"
											class="cursor-pointer text-neutral-400 transition-colors hover:text-blue-400"
											aria-label="Editar caja"
											onclick={() => abrirEdicion(caja)}
										>
											<IconEdit size={16} />
										</button>
									{/snippet}
								</Hint>
								<Hint text="Eliminar caja">
									{#snippet children()}
										<button
											type="button"
											class="cursor-pointer text-neutral-400 transition-colors hover:text-red-400"
											aria-label="Eliminar caja"
											onclick={() => pedirEliminar(caja)}
										>
											<IconTrash size={16} />
										</button>
									{/snippet}
								</Hint>
							</div>
						{/snippet}
						{@render cell({ class: 'px-3 py-2', children: cellAcciones })}
					{/snippet}
					{@render row({ children: rowData })}
				{/each}
			{/if}
		{/snippet}
	</Table>
</div>

<Modal bind:isOpen={formOpen} onClose={cerrarForm} title={editing ? 'Editar caja' : 'Nueva caja'}>
	<div class="grid w-100 gap-3 p-3">
		<Input
			id="cajaNombre"
			label="Nombre de la caja / puesto"
			bind:value={nombre}
			placeholder="Ej. CAJA-4"
			maxlength={60}
			required
		/>

		<div class="flex flex-col gap-1">
			<Input
				id="cajaIp"
				label="IP de la caja (opcional)"
				bind:value={ip}
				placeholder="Ej. 192.168.1.50"
				maxlength={120}
			/>
			<span class="text-xs text-brand-text-secondary">
				Dirección de red del equipo donde se instalará esta caja. Es la IP de la
				<strong class="text-brand-text-primary">caja</strong>, no la del servidor principal. Déjelo
				vacío si aún no se asigna.
			</span>
		</div>
	</div>

	{#if errorForm}
		<div class="px-3 pb-1 text-xs text-red-400">
			{errorForm}
		</div>
	{/if}

	<div class="flex items-center justify-end gap-3 p-3">
		<Button type="button" variant="outline" onclick={cerrarForm}>Cancelar</Button>
		<Button type="button" variant="primary" onclick={guardar} disabled={guardando}>
			{guardando ? 'Guardando...' : editing ? 'Actualizar' : 'Crear caja'}
		</Button>
	</div>
</Modal>

<Modal bind:isOpen={deleteOpen} onClose={cerrarEliminar} title="Eliminar caja">
	<div class="grid w-100 gap-2 p-3">
		<div class="flex flex-col gap-1">
			<span class="text-sm text-brand-text-secondary">¿Eliminar la caja seleccionada?</span>
			<span class="font-mono text-base font-semibold text-brand-text-primary">
				{deleteTarget?.nombre ?? ''}
			</span>
		</div>
		<p class="text-xs text-brand-text-secondary">
			Esta acción no se puede deshacer. No se permitirá eliminar cajas con un turno abierto o
			asignadas a vendedores activos.
		</p>
	</div>

	{#if errorDelete}
		<div class="px-3 pb-1 text-xs text-red-400">
			{errorDelete}
		</div>
	{/if}

	<div class="flex items-center justify-end gap-3 p-3">
		<Button type="button" variant="outline" onclick={cerrarEliminar}>Cancelar</Button>
		<Button type="button" variant="danger" onclick={confirmarEliminar} disabled={eliminando}>
			{eliminando ? 'Eliminando...' : 'Eliminar'}
		</Button>
	</div>
</Modal>
