/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        accent: {
          DEFAULT: 'rgb(20, 125, 110)',
          light: 'rgb(20, 125, 110, 0.15)',
        }
      }
    },
  },
  plugins: [],
}

