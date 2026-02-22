<script>
  import { invoke } from '@tauri-apps/api/tauri';
  import { goto } from 'svelte-routing';

  // Form state
  let identificationNumber = '';
  let username = '';
  let role = 'ENFERMERIA';
  let password = '';
  let confirmPassword = '';
  let securityQuestions = [
    { question: '', answer: '' },
    { question: '', answer: '' },
    { question: '', answer: '' }
  ];
  
  let errorMessage = '';
  let successMessage = '';
  let loading = false;

  const roles = [
    { value: 'ENFERMERIA', label: 'Enfermería' },
    { value: 'ENFERMERIA RURAL', label: 'Enfermería Rural' },
    { value: 'AUXILIAR DE ENFERMERIA', label: 'Auxiliar de Enfermería' }
  ];

  async function handleRegister() {
    // Basic validation
    if (!identificationNumber || !username || !password || !confirmPassword) {
      errorMessage = 'Por favor complete todos los campos obligatorios';
      return;
    }

    if (password !== confirmPassword) {
      errorMessage = 'Las contraseñas no coinciden';
      return;
    }

    if (password.length < 8) {
      errorMessage = 'La contraseña debe tener al menos 8 caracteres';
      return;
    }

    // Check security questions
    for (let i = 0; i < securityQuestions.length; i++) {
      if (!securityQuestions[i].question || !securityQuestions[i].answer) {
        errorMessage = `Por favor complete la pregunta y respuesta de seguridad ${i + 1}`;
        return;
      }
    }

    loading = true;
    errorMessage = '';
    successMessage = '';

    try {
      const form = {
        identification_number: identificationNumber,
        username: username,
        role: role,
        password: password,
        security_questions: securityQuestions
      };

      const response = await invoke('register_user', { form });

      if (response.success) {
        successMessage = response.message;
        // Reset form
        identificationNumber = '';
        username = '';
        role = 'ENFERMERIA';
        password = '';
        confirmPassword = '';
        securityQuestions = [
          { question: '', answer: '' },
          { question: '', answer: '' },
          { question: '', answer: '' }
        ];
      } else {
        errorMessage = response.message || 'Error en el registro';
      }
    } catch (err) {
      console.error('Registration error:', err);
      errorMessage = err.toString() || 'Error desconocido durante el registro';
    } finally {
      loading = false;
    }
  }

  function addSecurityQuestion() {
    if (securityQuestions.length < 5) {
      securityQuestions = [...securityQuestions, { question: '', answer: '' }];
    }
  }

  function removeSecurityQuestion(index) {
    if (securityQuestions.length > 2) {
      securityQuestions = securityQuestions.filter((_, i) => i !== index);
    }
  }

  function goToLogin() {
    goto('/login');
  }
</script>

<div class="min-h-screen flex items-center justify-center bg-gradient-to-br from-ecuador-yellow to-ecuador-blue py-12 px-4 sm:px-6 lg:px-8">
  <div class="max-w-2xl w-full space-y-8 bg-white p-8 rounded-xl shadow-lg">
    <div>
      <h2 class="mt-6 text-center text-3xl font-extrabold text-gray-900">
        Registro de Usuario
      </h2>
      <p class="mt-2 text-center text-sm text-gray-600">
        Complete sus datos para crear una nueva cuenta
      </p>
    </div>
    
    <form class="mt-8 space-y-6" on:submit|preventDefault={handleRegister}>
      <div class="grid grid-cols-1 gap-y-4 gap-x-6 sm:grid-cols-2">
        <div class="sm:col-span-2">
          <label for="identification-number" class="block text-sm font-medium text-gray-700">
            Número de Identificación *
          </label>
          <div class="mt-1">
            <input
              id="identification-number"
              name="identification-number"
              type="text"
              autocomplete="off"
              required
              bind:value={identificationNumber}
              class="appearance-none block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm placeholder-gray-400 focus:outline-none focus:ring-misp-green focus:border-misp-green sm:text-sm"
              placeholder="Ingrese su número de identificación"
            />
          </div>
        </div>
        
        <div>
          <label for="username" class="block text-sm font-medium text-gray-700">
            Nombre de Usuario *
          </label>
          <div class="mt-1">
            <input
              id="username"
              name="username"
              type="text"
              autocomplete="off"
              required
              bind:value={username}
              class="appearance-none block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm placeholder-gray-400 focus:outline-none focus:ring-misp-green focus:border-misp-green sm:text-sm"
              placeholder="Nombre de usuario"
            />
          </div>
        </div>
        
        <div>
          <label for="role" class="block text-sm font-medium text-gray-700">
            Rol *
          </label>
          <div class="mt-1">
            <select
              id="role"
              name="role"
              required
              bind:value={role}
              class="appearance-none block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm placeholder-gray-400 focus:outline-none focus:ring-misp-green focus:border-misp-green sm:text-sm"
            >
              {#each roles as option}
                <option value={option.value}>{option.label}</option>
              {/each}
            </select>
          </div>
        </div>
        
        <div>
          <label for="password" class="block text-sm font-medium text-gray-700">
            Contraseña *
          </label>
          <div class="mt-1">
            <input
              id="password"
              name="password"
              type="password"
              required
              bind:value={password}
              class="appearance-none block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm placeholder-gray-400 focus:outline-none focus:ring-misp-green focus:border-misp-green sm:text-sm"
              placeholder="Contraseña"
            />
          </div>
        </div>
        
        <div>
          <label for="confirm-password" class="block text-sm font-medium text-gray-700">
            Confirmar Contraseña *
          </label>
          <div class="mt-1">
            <input
              id="confirm-password"
              name="confirm-password"
              type="password"
              required
              bind:value={confirmPassword}
              class="appearance-none block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm placeholder-gray-400 focus:outline-none focus:ring-misp-green focus:border-misp-green sm:text-sm"
              placeholder="Confirmar contraseña"
            />
          </div>
        </div>
      </div>

      <!-- Security Questions Section -->
      <div class="border-t border-gray-200 pt-6">
        <h3 class="text-lg font-medium text-gray-900">Preguntas de Seguridad *</h3>
        <p class="mt-1 text-sm text-gray-500">Estas preguntas se usarán para recuperar su contraseña en caso de olvido.</p>
        
        {#each securityQuestions as sq, index}
          <div class="mt-4 p-4 border rounded-md bg-gray-50">
            <div class="grid grid-cols-1 gap-y-4 gap-x-6 sm:grid-cols-2">
              <div>
                <label for="security-question-{index}" class="block text-sm font-medium text-gray-700">
                  Pregunta de Seguridad {index + 1} *
                </label>
                <div class="mt-1">
                  <input
                    id="security-question-{index}"
                    name="security-question-{index}"
                    type="text"
                    required
                    bind:value={sq.question}
                    class="appearance-none block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm placeholder-gray-400 focus:outline-none focus:ring-misp-green focus:border-misp-green sm:text-sm"
                    placeholder="Ingrese su pregunta de seguridad"
                  />
                </div>
              </div>
              
              <div>
                <label for="security-answer-{index}" class="block text-sm font-medium text-gray-700">
                  Respuesta {index + 1} *
                </label>
                <div class="mt-1">
                  <input
                    id="security-answer-{index}"
                    name="security-answer-{index}"
                    type="text"
                    required
                    bind:value={sq.answer}
                    class="appearance-none block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm placeholder-gray-400 focus:outline-none focus:ring-misp-green focus:border-misp-green sm:text-sm"
                    placeholder="Ingrese su respuesta"
                  />
                </div>
              </div>
            </div>
            
            {#if securityQuestions.length > 2}
              <div class="mt-2">
                <button 
                  type="button" 
                  on:click={() => removeSecurityQuestion(index)}
                  class="inline-flex items-center px-3 py-1 border border-transparent text-xs font-medium rounded text-red-700 bg-red-100 hover:bg-red-200 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-red-500"
                >
                  Eliminar Pregunta
                </button>
              </div>
            {/if}
          </div>
        {/each}
        
        {#if securityQuestions.length < 5}
          <div class="mt-4">
            <button 
              type="button" 
              on:click={addSecurityQuestion}
              class="inline-flex items-center px-3 py-2 border border-transparent text-sm leading-4 font-medium rounded-md text-misp-green bg-white hover:bg-gray-50 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-misp-green"
            >
              + Agregar otra pregunta
            </button>
          </div>
        {/if}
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

      {#if successMessage}
        <div class="rounded-md bg-green-50 p-4">
          <div class="flex">
            <div class="flex-shrink-0">
              <svg class="h-5 w-5 text-green-400" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="currentColor">
                <path fill-rule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clip-rule="evenodd" />
              </svg>
            </div>
            <div class="ml-3">
              <h3 class="text-sm font-medium text-green-800">{successMessage}</h3>
            </div>
          </div>
        </div>
      {/if}

      <div class="flex justify-between">
        <button
          type="submit"
          disabled={loading}
          class="group relative flex justify-center py-2 px-4 border border-transparent text-sm font-medium rounded-md text-white bg-misp-green hover:bg-green-700 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-misp-green disabled:opacity-50"
        >
          {#if loading}
            <svg class="animate-spin -ml-1 mr-3 h-5 w-5 text-white" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
              <circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
              <path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
            </svg>
            Registrando...
          {:else}
            Registrar Usuario
          {/if}
        </button>
        
        <button type="button" on:click={goToLogin} class="text-sm font-medium text-misp-blue hover:text-blue-700 self-center">
          ← Volver al inicio de sesión
        </button>
      </div>
    </form>
  </div>
</div>