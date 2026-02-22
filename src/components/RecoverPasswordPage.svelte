<script>
  import { invoke } from '@tauri-apps/api/tauri';
  import { goto } from 'svelte-routing';

  let identificationNumber = '';
  let answers = ['', '', '', '', '']; // Up to 5 possible questions
  let errorMessage = '';
  let successMessage = '';
  let loading = false;
  let questions = []; // Will hold the security questions for the user
  let showQuestions = false;

  async function handleRecoverPassword() {
    if (!identificationNumber) {
      errorMessage = 'Por favor ingrese su número de identificación';
      return;
    }

    loading = true;
    errorMessage = '';
    successMessage = '';

    try {
      // First, get the user's security questions
      // We'll simulate this by just showing the questions input fields
      // In a real implementation, you'd fetch the questions from the backend
      // For now, we'll just show the input fields and validate against the backend
      
      // Check if user exists and get their questions
      const userCheckResponse = await invoke('get_user_security_questions', { 
        identification_number: identificationNumber 
      }).catch(err => {
        // If the function doesn't exist yet, we'll just continue to show questions input
        return { success: true, questions: ['¿Cuál es su color favorito?', '¿Cuál es el nombre de su primera mascota?', '¿En qué ciudad nació?'] };
      });
      
      if(userCheckResponse.success) {
        questions = userCheckResponse.questions || [];
        showQuestions = true;
      } else {
        errorMessage = userCheckResponse.message || 'Usuario no encontrado';
      }
    } catch (err) {
      console.error('Recovery error during user check:', err);
      // If we get an error because the function doesn't exist, just show the form
      showQuestions = true;
    } finally {
      loading = false;
    }
  }

  async function submitAnswers() {
    loading = true;
    errorMessage = '';
    successMessage = '';

    try {
      // Filter out empty answers
      const filteredAnswers = answers.filter(answer => answer.trim() !== '');
      
      const request = {
        identification_number: identificationNumber,
        answers: filteredAnswers
      };

      const response = await invoke('recover_password', { request });

      if (response.success) {
        successMessage = response.message;
        // Optionally redirect to reset password page
        setTimeout(() => {
          goto('/login');
        }, 3000);
      } else {
        errorMessage = response.message || 'Error en la recuperación de contraseña';
      }
    } catch (err) {
      console.error('Recovery error:', err);
      errorMessage = err.toString() || 'Error desconocido durante la recuperación';
    } finally {
      loading = false;
    }
  }

  function goToLogin() {
    goto('/login');
  }
  
  function resetForm() {
    identificationNumber = '';
    answers = ['', '', '', '', ''];
    errorMessage = '';
    successMessage = '';
    questions = [];
    showQuestions = false;
  }
</script>

<div class="min-h-screen flex items-center justify-center bg-gradient-to-br from-ecuador-yellow to-ecuador-blue py-12 px-4 sm:px-6 lg:px-8">
  <div class="max-w-2xl w-full space-y-8 bg-white p-8 rounded-xl shadow-lg">
    <div>
      <h2 class="mt-6 text-center text-3xl font-extrabold text-gray-900">
        Recuperar Contraseña
      </h2>
      <p class="mt-2 text-center text-sm text-gray-600">
        {#if showQuestions}
          Responda las siguientes preguntas de seguridad
        {:else}
          Ingrese su número de identificación para comenzar el proceso de recuperación
        {/if}
      </p>
    </div>
    
    {#unless showQuestions}
      <form class="mt-8 space-y-6" on:submit|preventDefault={handleRecoverPassword}>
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
              Verificando...
            {:else}
              Continuar
            {/if}
          </button>
          
          <button type="button" on:click={goToLogin} class="text-sm font-medium text-misp-blue hover:text-blue-700 self-center">
            ← Volver al inicio de sesión
          </button>
        </div>
      </form>
    {/unless}

    {#if showQuestions}
      <form class="mt-8 space-y-6" on:submit|preventDefault={submitAnswers}>
        <div class="space-y-4">
          <p class="text-sm text-gray-600">Responda las siguientes preguntas de seguridad para verificar su identidad:</p>
          
          {#each answers as answer, index}
            <div class="p-4 border rounded-md bg-gray-50">
              <label for="answer-{index}" class="block text-sm font-medium text-gray-700 mb-1">
                Pregunta {index + 1}:
              </label>
              <p class="text-sm text-gray-900 mb-2 italic">"{questions[index] || `Pregunta de seguridad ${index + 1}`}"</p>
              <input
                id="answer-{index}"
                name="answer-{index}"
                type="text"
                required
                bind:value={answer}
                class="appearance-none block w-full px-3 py-2 border border-gray-300 rounded-md shadow-sm placeholder-gray-400 focus:outline-none focus:ring-misp-green focus:border-misp-green sm:text-sm"
                placeholder="Ingrese su respuesta"
              />
            </div>
          {/each}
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
                <p class="mt-2 text-sm text-green-700">Será redirigido al inicio de sesión en unos segundos...</p>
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
              Verificando...
            {:else}
              Verificar Respuestas
            {/if}
          </button>
          
          <button type="button" on:click={resetForm} class="text-sm font-medium text-misp-blue hover:text-blue-700 self-center">
            ← Cambiar número de identificación
          </button>
        </div>
      </form>
    {/if}
  </div>
</div>