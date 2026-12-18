import type { Config } from 'tailwindcss';

/** Builds a Tailwind color that supports opacity modifiers (e.g. `bg-brand/10`). */
const channel = (name: string) => `rgb(var(--${name}-rgb) / <alpha-value>)`;

export default {
  darkMode: ['class'],
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: {
        bg: channel('bg'),
        surface: channel('surface'),
        'surface-2': channel('surface-2'),
        raised: channel('raised'),
        border: channel('border'),
        'border-strong': 'var(--border-strong)',
        text: channel('text'),
        muted: channel('muted'),
        faint: 'var(--faint)',
        brand: channel('brand'),
        safe: channel('safe'),
        rebuildable: channel('rebuildable'),
        review: channel('review'),
        notrec: channel('notrec'),
        locked: channel('locked'),
        overlay: 'rgb(var(--overlay) / <alpha-value>)',
      },
      fontFamily: {
        sans: [
          '"Segoe UI Variable Text"',
          '"Segoe UI Variable"',
          '"Segoe UI"',
          '"Noto Sans Bengali"',
          '"Hind Siliguri"',
          'system-ui',
          'sans-serif',
        ],
        display: [
          '"Segoe UI Variable Display"',
          '"Segoe UI Variable"',
          '"Segoe UI"',
          '"Noto Sans Bengali"',
          'system-ui',
          'sans-serif',
        ],
        mono: ['"Cascadia Mono"', '"Cascadia Code"', 'Consolas', 'monospace'],
      },
      borderRadius: {
        card: '14px',
        btn: '9px',
      },
      boxShadow: {
        soft: '0 1px 2px rgb(var(--shadow-color) / 0.06), 0 8px 24px -12px rgb(var(--shadow-color) / 0.18)',
        float:
          '0 2px 6px rgb(var(--shadow-color) / 0.10), 0 24px 48px -16px rgb(var(--shadow-color) / 0.38)',
      },
      opacity: {
        8: '0.08',
        12: '0.12',
        35: '0.35',
        45: '0.45',
        85: '0.85',
      },
    },
  },
  plugins: [],
} satisfies Config;
