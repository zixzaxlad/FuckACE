import { createTheme, type ThemeOptions } from '@mui/material/styles';

export interface PaletteTokens {
  bg: string;
  bgElev: string;
  bgSubtle: string;
  bgHover: string;
  border: string;
  borderStrong: string;
  ink: string;
  ink2: string;
  ink3: string;
  accent: string;
  accentHover: string;
  accentFg: string;
  accentTint: string;
  ok: string;
  okTint: string;
  warn: string;
  warnTint: string;
  danger: string;
  dangerTint: string;
}

export const darkTokens: PaletteTokens = {
  bg: '#141413',
  bgElev: '#1b1b19',
  bgSubtle: '#22221f',
  bgHover: '#2a2a26',
  border: 'rgba(244, 242, 236, 0.085)',
  borderStrong: 'rgba(244, 242, 236, 0.16)',
  ink: '#f2f0ea',
  ink2: '#a5a299',
  ink3: '#6f6c64',
  accent: '#eceae4',
  accentHover: '#ffffff',
  accentFg: '#141413',
  accentTint: 'rgba(236, 234, 228, 0.1)',
  ok: '#4cb782',
  okTint: 'rgba(76, 183, 130, 0.13)',
  warn: '#d89b3c',
  warnTint: 'rgba(216, 155, 60, 0.13)',
  danger: '#e05a54',
  dangerTint: 'rgba(224, 90, 84, 0.13)',
};

export const lightTokens: PaletteTokens = {
  bg: '#f6f5f1',
  bgElev: '#fcfbf9',
  bgSubtle: '#eeece6',
  bgHover: '#e5e2da',
  border: 'rgba(28, 26, 22, 0.09)',
  borderStrong: 'rgba(28, 26, 22, 0.17)',
  ink: '#1a1917',
  ink2: '#5c5952',
  ink3: '#8c887e',
  accent: '#1c1b18',
  accentHover: '#302e29',
  accentFg: '#faf9f6',
  accentTint: 'rgba(28, 27, 24, 0.08)',
  ok: '#25855a',
  okTint: 'rgba(37, 133, 90, 0.11)',
  warn: '#b7791f',
  warnTint: 'rgba(183, 121, 31, 0.12)',
  danger: '#c9443e',
  dangerTint: 'rgba(201, 68, 62, 0.11)',
};

export const FONT_SANS =
  '"Segoe UI Variable", "Segoe UI", "HarmonyOS Sans SC", "PingFang SC", "Microsoft YaHei UI", sans-serif';
export const FONT_MONO =
  '"Cascadia Mono", "JetBrains Mono", ui-monospace, SFMono-Regular, Consolas, monospace';

function buildThemeOptions(mode: 'dark' | 'light', t: PaletteTokens): ThemeOptions {
  const thumb = mode === 'dark' ? 'rgba(244, 242, 236, 0.16)' : 'rgba(28, 26, 22, 0.18)';
  const thumbHover = mode === 'dark' ? 'rgba(244, 242, 236, 0.28)' : 'rgba(28, 26, 22, 0.32)';

  return {
    palette: {
      mode,
      primary: {
        main: t.accent,
        contrastText: t.accentFg,
      },
      secondary: {
        main: t.ink2,
      },
      success: {
        main: t.ok,
      },
      warning: {
        main: t.warn,
      },
      error: {
        main: t.danger,
      },
      info: {
        main: t.ink2,
      },
      background: {
        default: t.bg,
        paper: t.bgElev,
      },
      text: {
        primary: t.ink,
        secondary: t.ink2,
        disabled: t.ink3,
      },
      divider: t.border,
    },
    shape: {
      borderRadius: 8,
    },
    typography: {
      fontFamily: FONT_SANS,
      button: {
        textTransform: 'none',
        fontWeight: 600,
      },
    },
    components: {
      MuiCssBaseline: {
        styleOverrides: {
          ':root': {
            '--fa-bg': t.bg,
            '--fa-bg-elev': t.bgElev,
            '--fa-bg-subtle': t.bgSubtle,
            '--fa-bg-hover': t.bgHover,
            '--fa-border': t.border,
            '--fa-border-strong': t.borderStrong,
            '--fa-ink': t.ink,
            '--fa-ink-2': t.ink2,
            '--fa-ink-3': t.ink3,
            '--fa-accent': t.accent,
            '--fa-accent-hover': t.accentHover,
            '--fa-accent-fg': t.accentFg,
            '--fa-accent-tint': t.accentTint,
            '--fa-ok': t.ok,
            '--fa-ok-tint': t.okTint,
            '--fa-warn': t.warn,
            '--fa-warn-tint': t.warnTint,
            '--fa-danger': t.danger,
            '--fa-danger-tint': t.dangerTint,
            '--fa-sans': FONT_SANS,
            '--fa-mono': FONT_MONO,
          },
          'html, body, #root': {
            height: '100%',
            margin: 0,
            padding: 0,
            backgroundColor: t.bg,
            color: t.ink,
            overflow: 'hidden',
            WebkitFontSmoothing: 'antialiased',
          },
          '*::-webkit-scrollbar': {
            width: 6,
            height: 6,
          },
          '*::-webkit-scrollbar-track': {
            background: 'transparent',
          },
          '*::-webkit-scrollbar-thumb': {
            backgroundColor: thumb,
            borderRadius: 3,
          },
          '*::-webkit-scrollbar-thumb:hover': {
            backgroundColor: thumbHover,
          },
        },
      },
      MuiPaper: {
        styleOverrides: {
          root: {
            backgroundImage: 'none',
          },
        },
      },
      MuiDialog: {
        styleOverrides: {
          paper: {
            backgroundColor: t.bgElev,
            border: `1px solid ${t.borderStrong}`,
            borderRadius: 10,
            boxShadow:
              mode === 'dark'
                ? '0 20px 56px rgba(0, 0, 0, 0.55)'
                : '0 20px 50px rgba(24, 22, 18, 0.14)',
          },
        },
      },
      MuiDialogTitle: {
        styleOverrides: {
          root: {
            fontSize: '0.95rem',
            fontWeight: 600,
            padding: '14px 18px',
          },
        },
      },
      MuiDialogContent: {
        styleOverrides: {
          root: {
            padding: '14px 18px',
            borderColor: t.border,
          },
        },
      },
      MuiDialogActions: {
        styleOverrides: {
          root: {
            padding: '10px 18px 14px',
            gap: 6,
          },
        },
      },
      MuiButton: {
        defaultProps: {
          disableElevation: true,
        },
        styleOverrides: {
          root: {
            borderRadius: 7,
            fontSize: '0.78rem',
            fontWeight: 600,
            lineHeight: 1.2,
          },
          containedPrimary: {
            backgroundColor: t.accent,
            color: t.accentFg,
            '&:hover': {
              backgroundColor: t.accentHover,
            },
          },
          outlined: {
            borderColor: t.borderStrong,
            color: t.ink,
            fontWeight: 500,
            '&:hover': {
              borderColor: t.borderStrong,
              backgroundColor: t.bgHover,
            },
          },
        },
      },
      MuiTooltip: {
        defaultProps: {
          enterDelay: 350,
        },
        styleOverrides: {
          tooltip: {
            backgroundColor: mode === 'dark' ? '#2a2a26' : '#1c1b18',
            color: '#f2f0ea',
            fontSize: '0.72rem',
            lineHeight: 1.45,
            padding: '6px 10px',
            borderRadius: 6,
            border: `1px solid ${t.borderStrong}`,
          },
          arrow: {
            color: mode === 'dark' ? '#2a2a26' : '#1c1b18',
          },
        },
      },
      MuiSlider: {
        styleOverrides: {
          root: {
            color: t.accent,
            height: 4,
          },
          thumb: {
            width: 12,
            height: 12,
            boxShadow: 'none',
            '&:hover, &.Mui-focusVisible': {
              boxShadow: `0 0 0 5px ${t.accentTint}`,
            },
          },
          rail: {
            backgroundColor: t.borderStrong,
            opacity: 1,
          },
        },
      },
      MuiOutlinedInput: {
        styleOverrides: {
          root: {
            backgroundColor: t.bg,
            fontSize: '0.8rem',
            '& .MuiOutlinedInput-notchedOutline': {
              borderColor: t.borderStrong,
            },
            '&:hover .MuiOutlinedInput-notchedOutline': {
              borderColor: t.ink2,
            },
            '&.Mui-focused .MuiOutlinedInput-notchedOutline': {
              borderColor: t.accent,
              borderWidth: 1,
            },
          },
        },
      },
      MuiChip: {
        styleOverrides: {
          root: {
            fontWeight: 500,
            borderRadius: 6,
          },
        },
      },
    },
  };
}

export const darkTheme = createTheme(buildThemeOptions('dark', darkTokens));
export const lightTheme = createTheme(buildThemeOptions('light', lightTokens));
