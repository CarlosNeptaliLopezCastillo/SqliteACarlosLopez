<script>
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/tauri';
  import { goto } from 'svelte-routing';

  let identificationNumber = '';
  let password = '';
  let errorMessage = '';
  let loading = false;

  async function handleLogin() {
    if (!identificationNumber || !password) {
      errorMessage = 'Por favor ingrese número de identificación y contraseña';
      return;
    }

    loading = true;
    errorMessage = '';

    try {
      const response = await invoke('login_user', {
        form: {
          identification_number: identificationNumber,
          password: password
        }
      });

      if (response.success) {
        // Redirect to dashboard
        goto('/dashboard');
      } else {
        errorMessage = response.message || 'Error en el inicio de sesión';
      }
    } catch (err) {
      console.error('Login error:', err);
      errorMessage = err.toString() || 'Error desconocido durante el inicio de sesión';
    } finally {
      loading = false;
    }
  }

  function goToRegister() {
    goto('/register');
  }

  function goToRecoverPassword() {
    goto('/recover-password');
  }
</script>

<div class="min-h-screen flex items-center justify-center bg-gradient-to-br from-ecuador-yellow to-ecuador-blue py-12 px-4 sm:px-6 lg:px-8">
  <div class="max-w-md w-full space-y-8 bg-white p-8 rounded-xl shadow-lg">
    <div>
      <h2 class="mt-6 text-center text-3xl font-extrabold text-gray-900">
        Sistema de Datos UCI
      </h2>
      <p class="mt-2 text-center text-sm text-gray-600">
        Ingrese sus credenciales para acceder al sistema
      </p>
    </div>
    
    <form class="mt-8 space-y-6" on:submit|preventDefault={handleLogin}>
      <div class="rounded-md shadow-sm -space-y-px">
        <div>
          <label for="identification-number" class="sr-only">Número de Identificación</label>
          <input
            id="identification-number"
            name="identification-number"
            type="text"
            autocomplete="off"
            required
            bind:value={identificationNumber}
            class="appearance-none rounded-none relative block w-full px-3 py-2 border border-gray-300 placeholder-gray-500 text-gray-900 rounded-t-md focus:outline-none focus:ring-misp-green focus:border-misp-green focus:z-10 sm:text-sm"
            placeholder="Número de identificación"
          />
        </div>
        <div>
          <label for="password" class="sr-only">Contraseña</label>
          <input
            id="password"
            name="password"
            type="password"
            autocomplete="current-password"
            required
            bind:value={password}
            class="appearance-none rounded-none relative block w-full px-3 py-2 border border-gray-300 placeholder-gray-500 text-gray-900 rounded-b-md focus:outline-none focus:ring-misp-green focus:border-misp-green focus:z-10 sm:text-sm"
            placeholder="Contraseña"
          />
        </div>
      </div>

      {#if errorMessage}
        <div class="rounded-md bg-red-50 p-4">
          <div class="flex">
            <div class="flex-shrink-0">
              <svg class="h-5 w-5 text-red-400" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor">
                <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z" clip-rule="evenodd" />
              </svg>
            </div>
            <div class="ml-3">
              <h3 class="text-sm font-medium text-red-800">{errorMessage}</h3>
            </div>
          </div>
        </div>
      {/if}

      <div>
        <button
          type="submit"
          disabled={loading}
          class="group relative w-full flex justify-center py-2 px-4 border border-transparent text-sm font-medium rounded-md text-white bg-misp-green hover:bg-green-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-misp-green disabled:opacity-50"
        >
          {#if loading}
            <svg class="animate-spin -ml-1 mr-3 h-5 w-5 text-white" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
              <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
              <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
            </svg>
            Iniciando sesión...
          {:else}
            Iniciar Sesión
          {/if}
        </button>
      </div>

      <div class="flex justify-between">
        <button type="button" on:click={goToRegister} class="text-sm font-medium text-misp-blue hover:text-blue-700">
          ¿No tiene cuenta? Regístrese aquí
        </button>
        <button type="button" on:click={goToRecoverPassword} class="text-sm font-medium text-misp-blue hover:text-blue-700">
          ¿Olvidó su contraseña?
        </button>
      </div>
    </form>
  </div>
</div>