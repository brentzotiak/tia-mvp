/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        'tia-purple': '#8B5CF6',
        'tia-pink': '#EC4899',
        'tia-dark': '#1F2937',
      },
    },
  },
  plugins: [],
}
