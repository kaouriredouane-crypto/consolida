import './harden';
// Inter with its optical-size axis: display sizes get the tighter « Display » cut.
import '@fontsource-variable/inter/opsz.css';
// Source Serif 4 (OFL, exception C1 of 06/12/2026): titles of the « Éditorial » style.
import '@fontsource-variable/source-serif-4/opsz.css';
// Geist and Geist Mono (OFL, exception C1): « Instrument de précision » style.
import '@fontsource-variable/geist';
import '@fontsource-variable/geist-mono';
import './styles/index.css';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { RouterProvider } from '@tanstack/react-router';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { router } from './app/router';
import i18n, { applyDocumentLanguage, isLanguage } from './i18n';
import { TooltipProvider } from './components/ui/tooltip';
import { applyAccent } from './lib/color';
import { installFigureFlight } from './lib/figure-flight';
import { readPreference } from './lib/preferences';
import { applyVisualStyle } from './lib/theme';
import { applyDensity, usePreferences, watchSystemTheme } from './stores/preferences';

applyDocumentLanguage(isLanguage(i18n.language) ? i18n.language : 'fr');
watchSystemTheme();
applyDensity(usePreferences.getState().density);
applyVisualStyle(usePreferences.getState().visualStyle);
applyAccent(readPreference('accent'));
installFigureFlight();

const queryClient = new QueryClient({
  defaultOptions: { queries: { staleTime: Infinity, retry: 1, refetchOnWindowFocus: false } },
});

const container = document.getElementById('root');
if (container) {
  createRoot(container).render(
    <StrictMode>
      <QueryClientProvider client={queryClient}>
        <TooltipProvider>
          <RouterProvider router={router} />
        </TooltipProvider>
      </QueryClientProvider>
    </StrictMode>,
  );
}
