import type { Config } from 'tailwindcss';

export default {
  darkMode: ['class'],
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        bg: 'var(--bg)',
        surface: 'var(--surface)',
        'surface-2': 'var(--surface-2)',
        border: 'var(--border)',
        text: 'var(--text)',
        muted: 'var(--muted)',
        brand: 'var(--brand)',
        safe: 'var(--safe)',
        rebuildable: 'var(--rebuildable)',
        review: 'var(--review)',
        notrec: 'var(--notrec)',
        locked: 'var(--locked)',
      },
      fontFamily: {
        sans: [
          '"Segoe UI Variable"',
          '"Segoe UI"',
          'Inter',
          '"Noto Sans Bengali"',
          '"Hind Siliguri"',
          'system-ui',
          'sans-serif',
        ],
      },
      borderRadius: {
        card: '12px',
        btn: '8px',
      },
    },
  },
  plugins: [],
} satisfies Config;
