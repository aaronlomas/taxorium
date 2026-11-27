<script lang="ts">
	import { auth } from '$lib/features/auth';
	import { tenantStore } from '$lib/features/tenant';
	import { configLocalClient } from '$lib/integrations/tauri/deviceConfig';
	import Input from '$lib/components/core/primitives/forms/Input.svelte';
	import Button from '$lib/components/core/primitives/actions/Button.svelte';
	import FormCompany from '$lib/components/ui/features/account/company/FormCompany.svelte';
	import { open } from '@tauri-apps/plugin-dialog';
	import IconoTx from '$lib/components/core/primitives/icon/IconoTx.svelte';
	import Scroll from '$lib/components/core/primitives/Scroll.svelte';

	// ─── Tipos ─────────────────────────────────────────────────────────────────
	// 'login'    → formulario de inicio de sesión
	// 'register' → paso 1: datos del usuario (email + contraseña)
	// 'company'  → paso 2: datos de la empresa (solo registro nuevo)
	type Mode = 'login' | 'register' | 'company';

	const STEP_LABELS: Record<Mode, string> = {
		login: 'Iniciar sesión',
		register: 'Crear cuenta',
		company: 'Datos de la empresa'
	};

	const STEP_SUBTITLES: Record<Mode, string> = {
		login: 'Ingresa tus credenciales para continuar',
		register: 'Configura tu cuenta de administrador',
		company: 'Completa la información de tu empresa'
	};

	// ─── Props ─────────────────────────────────────────────────────────────────
	let { initialMode = 'login', onSuccess }: { initialMode?: Mode; onSuccess?: () => void } =
		$props();

	// ─── Estado ────────────────────────────────────────────────────────────────
	let mode = $state<Mode>('login');
	$effect(() => {
		mode = initialMode;
	});

	// Paso 1: datos del usuario
	let email = $state('');
	let password = $state('');
	let confirmPassword = $state('');

	// Paso 2: datos de la empresa (usando los mismos de FormCompany)
	let companyData = $state({
		ruc: '',
		razonSocial: '',
		nombreComercial: '',
		departamento: '',
		provincia: '',
		distrito: '',
		direccion: '',
		telefono: '',
		email: '',
		ubigeo: '',
		usuarioSol: '',
		claveSol: '',
		certificadoPath: '',
		certificadoPassword: ''
	});

	// UI
	let errorMsg = $state('');
	let successMsg = $state('');
	let loading = $state(false);

	function resetMessages() {
		errorMsg = '';
		successMsg = '';
	}

	function goToMode(next: Mode) {
		mode = next;
		resetMessages();
	}

	async function handleSelectCertificado() {
		try {
			const selected = await open({
				multiple: false,
				filters: [{ name: 'Certificados', extensions: ['p12', 'pfx'] }]
			});
			if (selected && typeof selected === 'string') {
				companyData.certificadoPath = selected;
			}
		} catch (err) {
			console.error('Error al seleccionar certificado:', err);
		}
	}

	// ─── Paso 1 → Paso 2: validar datos del usuario antes de avanzar ───────────
	function handleNextStep(e: Event) {
		e.preventDefault();
		resetMessages();

		if (password !== confirmPassword) {
			errorMsg = 'Las contraseñas no coinciden.';
			return;
		}
		if (password.length < 8) {
			errorMsg = 'La contraseña debe tener al menos 8 caracteres.';
			return;
		}

		goToMode('company');
	}

	// ─── Paso 2 → Crear cuenta en Supabase ─────────────────────────────────────
	async function guardarCertificadoLocal() {
		// El certificado y su clave se guardan en SQLite local, nunca en Supabase.
		// Mismo criterio que Mi Cuenta → Editar Información.
		try {
			if (companyData.certificadoPath.trim()) {
				await configLocalClient.set('certificado_path', companyData.certificadoPath.trim());
			}
			if (companyData.certificadoPassword) {
				await configLocalClient.set('clave_cert', companyData.certificadoPassword);
			}
		} catch {
			if (companyData.certificadoPath) {
				localStorage.setItem('taxorium_cert_path', companyData.certificadoPath);
			}
			if (companyData.certificadoPassword) {
				localStorage.setItem('taxorium_cert_pwd', companyData.certificadoPassword);
			}
		}
	}

	function datosDelTenant() {
		return {
			ruc: companyData.ruc.trim(),
			razon_social: companyData.razonSocial.trim(),
			nombre_comercial: companyData.nombreComercial.trim() || null,
			direccion: companyData.direccion.trim(),
			departamento: companyData.departamento.trim() || null,
			provincia: companyData.provincia.trim() || null,
			distrito: companyData.distrito.trim() || null,
			telefono: companyData.telefono.trim() || null,
			email: companyData.email.trim() || null,
			ubigeo: companyData.ubigeo.trim() || null,
			usuario_sol: companyData.usuarioSol.trim() || null,
			clave_sol: companyData.claveSol.trim() || null,
			configurado: true,
			activo: true
		};
	}

	async function handleCreateAccount() {
		resetMessages();

		if (!companyData.direccion.trim()) {
			errorMsg = 'La dirección fiscal es obligatoria.';
			return;
		}
		if (!companyData.departamento || !companyData.provincia || !companyData.distrito) {
			errorMsg = 'Selecciona el departamento, la provincia y el distrito del domicilio fiscal.';
			return;
		}

		loading = true;

		try {
			// 1. Crear el usuario en auth
			const { user, session } = await auth.signUp(email, password);

			if (user) {
				// 2. Guardar los datos de la empresa y el certificado local
				await guardarCertificadoLocal();
				const datos = datosDelTenant();

				if (session) {
					// Confirmación de correo desactivada: hay sesión y se puede insertar.
					try {
						await tenantStore.create(user.id, { ...datos, user_id: user.id });
					} catch {
						// Se reintenta al iniciar sesión.
						tenantStore.savePending(user.id, datos);
					}
				} else {
					// Confirmación de correo activada: aún no hay sesión, por lo que
					// las políticas RLS impiden insertar. Se difiere al primer login.
					tenantStore.savePending(user.id, datos);
				}
			}

			// Limpiar todo y volver al login
			email = '';
			password = '';
			confirmPassword = '';
			// reset company data
			companyData = {
				ruc: '',
				razonSocial: '',
				nombreComercial: '',
				departamento: '',
				provincia: '',
				distrito: '',
				direccion: '',
				telefono: '',
				email: '',
				ubigeo: '',
				usuarioSol: '',
				claveSol: '',
				certificadoPath: '',
				certificadoPassword: ''
			};
			goToMode('login');
			successMsg = session
				? 'Cuenta y empresa creadas. Tu sesión ya está iniciada.'
				: 'Cuenta y empresa creadas. Revisa tu correo para confirmar y luego inicia sesión.';
			if (session) onSuccess?.();
		} catch (err: unknown) {
			const msg = err instanceof Error ? err.message : 'Error desconocido';
			if (msg.includes('User already registered')) {
				errorMsg = 'Ya existe una cuenta con ese correo.';
			} else {
				errorMsg = msg;
			}
		} finally {
			loading = false;
		}
	}

	// ─── Login ─────────────────────────────────────────────────────────────────
	async function handleLogin(e: Event) {
		e.preventDefault();
		resetMessages();
		loading = true;

		try {
			await auth.signIn(email, password);
			onSuccess?.();
		} catch (err: unknown) {
			const msg = err instanceof Error ? err.message : 'Error desconocido';
			if (msg.includes('Invalid login credentials')) {
				errorMsg = 'Correo o contraseña incorrectos.';
			} else if (msg.includes('Email not confirmed')) {
				errorMsg = 'Confirma tu correo antes de iniciar sesión.';
			} else {
				errorMsg = msg;
			}
		} finally {
			loading = false;
		}
	}

	// Despacha al handler correcto según el paso activo
	function handleSubmit(e: Event) {
		if (mode === 'login') return handleLogin(e);
		if (mode === 'register') return handleNextStep(e);
		// company form is handled by FormCompany's own onSave
	}
</script>

<Scroll orientation="vertical" class="min-h-0">
	<div class="max-h-170">

    <div class="flex flex-col gap-4 p-4">
      <div class="flex">
        <div class="m-auto">
          <IconoTx size={32} />
        </div>
      </div>
  
      <div class="flex flex-col items-center">
        <h2 class="text-base font-bold tracking-[-0.02em] text-brand-text-primary">
          {STEP_LABELS[mode]}
        </h2>
        <p class="text-xs text-brand-text-secondary">
          {STEP_SUBTITLES[mode]}
        </p>
        {#if mode === 'register' || mode === 'company'}
          <!-- Indicador de pasos -->
          <div class="flex items-center gap-2 py-4 text-[0.6875rem]">
            <span
              class="flex size-4 items-center justify-center rounded-full text-[0.6rem] font-bold
              {mode === 'company'
                ? 'bg-emerald-500/20 text-emerald-400'
                : 'bg-blue-500/20 text-blue-400'}"
            >
              {mode === 'company' ? '✓' : '1'}
            </span>
  
            <span class={mode === 'company' ? 'text-brand-text-secondary' : 'text-blue-400'}
              >Cuenta</span
            >
  
            <span
              class="flex size-4 items-center justify-center rounded-full text-[0.6rem] font-bold
              {mode === 'company'
                ? 'bg-blue-500/20 text-blue-400'
                : 'bg-brand-bg-secondary text-brand-text-secondary'}">2</span
            >
            <span class={mode === 'company' ? 'text-blue-400' : 'text-brand-text-secondary'}
              >Empresa</span
            >
          </div>
        {/if}
      </div>
  
      {#if mode === 'company'}
        <!-- Paso 2: datos de la empresa -->
        <!-- Renderizamos FormCompany, omitiendo su título interno si es necesario, 
             pero reutilizando todos los campos y su botón de submit -->
  
        <FormCompany
          bind:ruc={companyData.ruc}
          bind:razonSocial={companyData.razonSocial}
          bind:nombreComercial={companyData.nombreComercial}
          bind:departamento={companyData.departamento}
          bind:provincia={companyData.provincia}
          bind:distrito={companyData.distrito}
          bind:direccion={companyData.direccion}
          bind:telefono={companyData.telefono}
          bind:email={companyData.email}
          bind:ubigeo={companyData.ubigeo}
          bind:usuarioSol={companyData.usuarioSol}
          bind:claveSol={companyData.claveSol}
          bind:certificadoPath={companyData.certificadoPath}
          bind:certificadoPassword={companyData.certificadoPassword}
          onSelectCertificado={handleSelectCertificado}
          onSave={handleCreateAccount}
          saving={loading}
          submitLabel="Crear Cuenta"
          savingLabel="Creando cuenta..."
        >
          {#snippet messages()}
            {#if errorMsg}
              <div
                role="alert"
                class="flex items-start gap-2 rounded-lg border border-red-500/20 bg-red-500/8 px-3 py-1.5 text-xs leading-relaxed text-red-300"
              >
                {errorMsg}
              </div>
            {/if}
            {#if successMsg}
              <div
                role="status"
                class="flex items-start gap-2 rounded-lg border border-emerald-500/20 bg-emerald-500/8 px-3 py-1.5 text-xs leading-relaxed text-emerald-300"
              >
                {successMsg}
              </div>
            {/if}
          {/snippet}
        </FormCompany>
      {:else}
        <form onsubmit={handleSubmit} class="flex flex-col gap-3.5">
          <!-- Paso 1: datos del usuario -->
          <Input
            id="pl-email"
            type="email"
            bind:value={email}
            label="Correo electrónico"
            placeholder="usuario@empresa.com"
            required
            autocomplete="email"
          />
  
          <Input
            id="pl-password"
            type="password"
            bind:value={password}
            label="Contraseña"
            placeholder="••••••••"
            required
            autocomplete={mode === 'login' ? 'current-password' : 'new-password'}
          />
  
          {#if mode === 'register'}
            <Input
              id="pl-confirm"
              type="password"
              bind:value={confirmPassword}
              label="Confirmar contraseña"
              placeholder="••••••••"
              required
              autocomplete="new-password"
            />
          {/if}
  
          {#if errorMsg}
            <div
              role="alert"
              class="flex items-start gap-2 rounded-lg border border-red-500/20 bg-red-500/8 px-3 py-1.5 text-xs leading-relaxed text-red-300"
            >
              <svg width="14" height="14" fill="none" class="mt-px shrink-0" viewBox="0 0 16 16"
                ><circle cx="8" cy="8" r="7" stroke="currentColor" stroke-width="1.5" /><path
                  stroke="currentColor"
                  stroke-linecap="round"
                  stroke-width="1.5"
                  d="M8 5v4m0 2v.5"
                /></svg
              >
              {errorMsg}
            </div>
          {/if}
  
          {#if successMsg}
            <div
              role="status"
              class="flex items-start gap-2 rounded-lg border border-emerald-500/20 bg-emerald-500/8 px-3 py-1.5 text-xs leading-relaxed text-emerald-300"
            >
              <svg width="14" height="14" fill="none" class="mt-px shrink-0" viewBox="0 0 16 16"
                ><circle cx="8" cy="8" r="7" stroke="currentColor" stroke-width="1.5" /><path
                  stroke="currentColor"
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  stroke-width="1.5"
                  d="m5 8 2 2 4-4"
                /></svg
              >
              {successMsg}
            </div>
          {/if}
  
          <Button
            id="pl-submit"
            type="submit"
            variant="primary"
            disabled={loading}
            class="mt-2 w-full"
          >
            {#if loading}
              <span
                class="size-3 shrink-0 animate-[spin_0.65s_linear_infinite] rounded-full border-2 border-white/25 border-t-white"
              ></span>
              {mode === 'login' ? 'Ingresando...' : 'Creando cuenta...'}
            {:else if mode === 'login'}
              Iniciar Sesión
            {:else if mode === 'register'}
              Siguiente
            {/if}
          </Button>
        </form>
      {/if}
  
      <div class="text-center text-xs text-brand-text-secondary">
        {#if mode === 'login'}
          <p class="m-0">
            ¿Primera vez? <button
              id="pl-switch-register"
              type="button"
              class="cursor-pointer border-0 bg-transparent p-0 font-[inherit] font-medium text-blue-500 transition-colors hover:text-blue-400 hover:underline"
              onclick={() => goToMode('register')}>Crear cuenta</button
            >
          </p>
        {:else if mode === 'register'}
          <p class="m-0">
            ¿Ya tienes cuenta? <button
              id="pl-switch-login"
              type="button"
              class="cursor-pointer border-0 bg-transparent p-0 font-[inherit] font-medium text-blue-500 transition-colors hover:text-blue-400 hover:underline"
              onclick={() => goToMode('login')}>Iniciar sesión</button
            >
          </p>
        {:else if mode === 'company'}
          <p class="m-0">
            <button
              id="pl-back-register"
              type="button"
              class="cursor-pointer border-0 bg-transparent p-0 font-[inherit] font-medium text-brand-text-secondary transition-colors hover:text-brand-text-primary hover:underline"
              onclick={() => goToMode('register')}>← Volver al paso anterior</button
            >
          </p>
        {/if}
      </div>
    </div>
  </div>
</Scroll>
