/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{svelte,js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        // Colores de los símbolos patrios del Ecuador
        'ecuador-yellow': '#FDDC2F',  // Amarillo de la bandera
        'ecuador-blue': '#0B389F',    // Azul de la bandera
        'ecuador-red': '#DE2035',     // Rojo de la bandera
        
        // Colores del Ministerio de Salud Pública del Ecuador
        'misp-yellow': '#FFCC00',     // Amarillo del MSP
        'misp-green': '#006633',      // Verde del MSP
        'misp-blue': '#003366',       // Azul del MSP
        'misp-red': '#CC0000',        // Rojo del MSP
      }
    },
  },
  plugins: [],
}