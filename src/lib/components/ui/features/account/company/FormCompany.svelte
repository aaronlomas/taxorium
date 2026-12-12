<script lang="ts">
	import { onMount, untrack, type Snippet } from 'svelte';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Select from '$lib/components/core/primitives/forms/Select.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import {
		catalogoStore,
		departamentosOptions,
		distritosOptions,
		provinciasOptions
	} from '$lib/features/catalogos';

	let {
		ruc = $bindable(),
		razonSocial = $bindable(),
		nombreComercial = $bindable(),
		departamento = $bindable(),
		provincia = $bindable(),
		distrito = $bindable(),
		direccion = $bindable(),
		telefono = $bindable(),
		telefono2 = $bindable(),
		email = $bindable(),
		ubigeo = $bindable(),
		usuarioSol = $bindable(),
		claveSol = $bindable(),
		certificadoPath = $bindable(),
		certificadoPassword = $bindable(),
		onSelectCertificado,
		onSave,
		saving = false,
		submitLabel = 'Guardar cambios',
		savingLabel = 'Guardando...',
		messages
	}: {
		ruc: string;
		razonSocial: string;
		nombreComercial: string;
		departamento: string;
		provincia: string;
		distrito: string;
		direccion: string;
		telefono: string;
		telefono2: string;
		email: string;
		ubigeo?: string;
		usuarioSol?: string;
		claveSol?: string;
		certificadoPath?: string;
		certificadoPassword?: string;
		onSelectCertificado?: () => void;
		/** Acción a ejecutar al enviar el formulario. */
		onSave: () => void;
		/** Bloquea el botón mientras la acción se ejecuta. */
		saving?: boolean;
		submitLabel?: string;
		savingLabel?: string;
		/** Contenido opcional a renderizar justo encima del botón (mensajes de error/éxito). */
		messages?: Snippet;
	} = $props();

	onMount(() => {
		catalogoStore.load();
	});

	const provinciasDisponibles = $derived($provinciasOptions(departamento));
	const distritosDisponibles = $derived($distritosOptions(departamento, provincia));

	function coincide(a: string, b: string): boolean {
		return a.localeCompare(b, 'es', { sensitivity: 'base' }) === 0;
	}

	$effect(() => {
		if (!$catalogoStore.loaded) return;
		if (provincia && !provinciasDisponibles.some((o) => coincide(String(o.value), provincia))) {
			provincia = '';
		}
	});

	$effect(() => {
		if (!$catalogoStore.loaded) return;
		if (distrito && !distritosDisponibles.some((o) => coincide(String(o.value), distrito))) {
			distrito = '';
		}
	});

	const codigoUbigeo = $derived.by(() => {
		if (!departamento || !provincia || !distrito) return undefined;
		return $catalogoStore.ubigeos.find(
			(u) =>
				coincide(u.departamento, departamento) &&
				coincide(u.provincia, provincia) &&
				coincide(u.distrito, distrito)
		)?.codigo;
	});

	$effect(() => {
		const codigo = codigoUbigeo;
		if (codigo && codigo !== untrack(() => ubigeo)) {
			ubigeo = codigo;
		}
	});

	function handleSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (saving) return;
		onSave();
	}
</script>

<form class="flex flex-col gap-4 rounded-md p-4" onsubmit={handleSubmit}>
	<div class="grid grid-cols-1 gap-4 md:grid-cols-2">
		<div class="md:col-span-2">
			<Input
				id="ruc"
				type="text"
				bind:value={ruc}
				label="RUC"
				placeholder="20123456789"
				maxlength={11}
				required
				validation="ruc"
			/>
		</div>

		<div class="md:col-span-2">
			<Input
				id="razon-social"
				type="text"
				bind:value={razonSocial}
				label="Razón social"
				placeholder="EMPRESA SAC"
				required
			/>
		</div>

		<Input
			id="nombre-comercial"
			type="text"
			bind:value={nombreComercial}
			label="Nombre comercial"
			placeholder="Mi Tienda (opcional)"
		/>

		<div class="grid gap-4 md:col-span-2 md:grid-cols-3">
			<Select
				id="departamento"
				label="Departamento"
				bind:value={departamento}
				options={$departamentosOptions}
				placeholder="Seleccionar"
				required
			/>
			<Select
				id="provincia"
				label="Provincia"
				bind:value={provincia}
				options={provinciasDisponibles}
				disabled={!departamento}
				placeholder="Seleccionar"
				required
			/>
			<Select
				id="distrito"
				label="Distrito"
				bind:value={distrito}
				options={distritosDisponibles}
				disabled={!provincia}
				placeholder="Seleccionar"
				required
			/>
		</div>

		<div class="md:col-span-2">
			<Input
				id="direccion"
				type="text"
				bind:value={direccion}
				label="Dirección fiscal (vía)"
				placeholder="Av. Javier Prado Este 123"
				required
			/>
			<p class="mt-1 text-xs text-brand-text-secondary">
				El comprobante mostrará la vía, el distrito, la provincia y el departamento.
			</p>
		</div>

		<Input
			id="telefono-empresa"
			type="tel"
			bind:value={telefono}
			label="Teléfono"
			placeholder="01-234-5678"
		/>

		<Input
			id="telefono2-empresa"
			type="tel"
			bind:value={telefono2}
			label="Teléfono 2 (opcional)"
			placeholder="987-654-321"
		/>

		<Input
			id="email-empresa"
			type="email"
			bind:value={email}
			label="Email de empresa"
			placeholder="contacto@empresa.com"
			validation="email"
		/>

		<div>
			<Input
				id="ubigeo"
				type="text"
				bind:value={ubigeo}
				label="Ubigeo"
				placeholder="150101 (Código INEI de 6 dígitos)"
				maxlength={6}
				validation="ubigeo"
			/>
			<p class="mt-1 text-xs text-brand-text-secondary">
				Se completa automáticamente al elegir departamento, provincia y distrito.
			</p>
		</div>

		<!-- SECCIÓN CREDENCIALES SUNAT -->
		<div class="mt-4 border-t border-brand-border pt-6 md:col-span-2">
			<h3 class="mb-4 text-lg font-semibold text-brand-text-primary">Credenciales SUNAT</h3>
			<div class="grid grid-cols-1 gap-4 md:grid-cols-2">
				<Input
					id="usuario-sol"
					type="text"
					bind:value={usuarioSol}
					label="Usuario SOL"
					placeholder="MODDATOS"
					required
				/>
				<Input
					id="clave-sol"
					type="password"
					bind:value={claveSol}
					label="Clave SOL"
					placeholder="••••••••"
					required
				/>
				<div class="md:col-span-2">
					<label for="" class="mb-2 block text-sm font-medium text-brand-text-secondary"
						>Certificado Digital (.p12)</label
					>
					<div class="flex gap-2">
						<Input
							id="certificado-path"
							type="text"
							bind:value={certificadoPath}
							placeholder="/ruta/al/certificado.p12"
							class="flex-1"
							readonly
							required
						/>
						{#if onSelectCertificado}
							<Button type="button" variant="secondary" onclick={onSelectCertificado}>
								Examinar
							</Button>
						{/if}
					</div>
					<p class="mt-1 text-xs text-brand-text-secondary">
						Selecciona el archivo .p12 de tu certificado digital para la firma de comprobantes.
					</p>
				</div>
				<Input
					id="certificado-password"
					type="password"
					bind:value={certificadoPassword}
					label="Contraseña del Certificado"
					placeholder="••••••••"
					required
				/>
			</div>
		</div>
	</div>

	<!-- MENSAJES / ACCIONES -->
	{#if messages}
		<div class="mt-4">
			{@render messages()}
		</div>
	{/if}

	<div class="flex justify-end">
		<Button type="submit" variant="primary" disabled={saving}>
			{#if saving}
				{savingLabel}
			{:else}
				{submitLabel}
			{/if}
		</Button>
	</div>
</form>
