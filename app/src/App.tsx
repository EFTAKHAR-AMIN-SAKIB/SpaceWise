import { useEffect } from 'react';
import { BrowserRouter } from 'react-router-dom';
import { AppRouter } from '@/app/router';
import { SplashScreen } from '@/components/SplashScreen';
import { getAppInfo, getSettings, isAdmin as fetchIsAdmin, isTauriRuntime } from '@/lib/api';
import { subscribeScanEvents } from '@/lib/events';
import { useScanStore } from '@/stores/scanStore';
import { useSettingsStore } from '@/stores/settingsStore';

export function App() {
  const setRuntimeInfo = useSettingsStore((s) => s.setRuntimeInfo);
  const hydrateSettings = useSettingsStore((s) => s.hydrateSettings);
  const setIsAdmin = useSettingsStore((s) => s.setIsAdmin);
  const loadDrives = useScanStore((s) => s.loadDrives);
  const handleProgress = useScanStore((s) => s.handleProgress);
  const handleDone = useScanStore((s) => s.handleDone);
  const handleCancelled = useScanStore((s) => s.handleCancelled);
  const handleError = useScanStore((s) => s.handleError);

  useEffect(() => {
    void getAppInfo()
      .then((info) => {
        setRuntimeInfo({
          version: info.version,
          sandboxMode: info.sandbox_mode,
        });
      })
      .catch(() => {});

    if (isTauriRuntime()) {
      void getSettings()
        .then(hydrateSettings)
        .catch(() => {});
      void fetchIsAdmin()
        .then(setIsAdmin)
        .catch(() => {});
    }

    void loadDrives();

    let cleanup: (() => void) | undefined;
    void subscribeScanEvents({
      onProgress: handleProgress,
      onDone: handleDone,
      onCancelled: handleCancelled,
      onError: (e) => handleError(e.scan_id, e.message),
    }).then((fn) => {
      cleanup = fn;
    });

    return () => {
      cleanup?.();
    };
  }, [
    setRuntimeInfo,
    hydrateSettings,
    setIsAdmin,
    loadDrives,
    handleProgress,
    handleDone,
    handleCancelled,
    handleError,
  ]);

  return (
    <BrowserRouter>
      <SplashScreen />
      <AppRouter />
    </BrowserRouter>
  );
}

export default App;
