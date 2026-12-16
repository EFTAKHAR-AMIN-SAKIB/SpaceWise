import { useEffect } from 'react';
import { BrowserRouter } from 'react-router-dom';
import { AppRouter } from '@/app/router';
import { getAppInfo } from '@/lib/api';
import { useSettingsStore } from '@/stores/settingsStore';

export function App() {
  const setRuntimeInfo = useSettingsStore((s) => s.setRuntimeInfo);

  useEffect(() => {
    void getAppInfo()
      .then((info) => {
        setRuntimeInfo({
          version: info.version,
          sandboxMode: info.sandbox_mode,
        });
      })
      .catch(() => {
        // Fallback already set in store defaults when previewed outside Tauri
      });
  }, [setRuntimeInfo]);

  return (
    <BrowserRouter>
      <AppRouter />
    </BrowserRouter>
  );
}

export default App;
