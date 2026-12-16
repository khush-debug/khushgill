/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ['./index.html', './src/**/*.rs'],
  darkMode: 'class',
  theme: {
    extend: {
      fontFamily: {
        grotesk: ['Host Grotesk', 'Inter', 'system-ui', 'sans-serif'],
        sans: ['Inter', 'system-ui', 'sans-serif'],
        serif: ['Playfair Display', 'Georgia', 'serif'],
        mono: ['JetBrains Mono', 'monospace'],
      },
      colors: {
        brand: {
          warmWhite: '#FAF9F6',
          lightStone: '#F0EFEB',
          charcoal: '#202522',
          slate: '#595F5B',
          tealDeep: '#176B5B',
          tealDark: '#105044',
          softGrey: '#DADDD7',
          emerald: '#176B5B',
          indigo: '#176B5B',
        },
      },
    },
  },
  plugins: [],
};
