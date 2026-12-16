import { Lock, Plus, Shield, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { relaunchAsAdmin } from '@/lib/api';
import { useSettingsStore } from '@/stores/settingsStore';

export function Settings() {
  const { t } = useTranslation();
  const {
    language,
    theme,
    largeFileMinMb,
    oldFileDays,
    permanentDeleteSafe,
    excludedFolders,
    appVersion,
    isAdmin,
    setLanguage,
    setTheme,
    setLargeFileMinMb,
    setOldFileDays,
    setPermanentDeleteSafe,
    addExcludedFolder,
    removeExcludedFolder,
  } = useSettingsStore();

  const [newFolder, setNewFolder] = useState('');

  return (
    <div className="max-w-3xl space-y-4">
      <Card className="space-y-4">
        <h2 className="text-base font-semibold">{t('settings.general')}</h2>

        <div className="flex items-center justify-between gap-4">
          <span className="text-sm">{t('settings.language')}</span>
          <div className="flex gap-2">
            <Button
              size="sm"
              variant={language === 'en' ? 'primary' : 'secondary'}
              onClick={() => setLanguage('en')}
            >
              English
            </Button>
            <Button
              size="sm"
              variant={language === 'bn' ? 'primary' : 'secondary'}
              onClick={() => setLanguage('bn')}
            >
              বাংলা
            </Button>
          </div>
        </div>

        <div className="flex items-center justify-between gap-4">
          <span className="text-sm">{t('settings.theme')}</span>
          <div className="flex gap-2">
            <Button
              size="sm"
              variant={theme === 'dark' ? 'primary' : 'secondary'}
              onClick={() => setTheme('dark')}
            >
              {t('settings.dark')}
            </Button>
            <Button
              size="sm"
              variant={theme === 'light' ? 'primary' : 'secondary'}
              onClick={() => setTheme('light')}
            >
              {t('settings.light')}
            </Button>
          </div>
        </div>
      </Card>

      <Card className="space-y-4">
        <h2 className="text-base font-semibold">{t('settings.thresholds')}</h2>

        <div className="flex items-center justify-between gap-4">
          <span className="text-sm">{t('settings.largeThreshold')}</span>
          <input
            type="number"
            min={10}
            value={largeFileMinMb}
            onChange={(e) => setLargeFileMinMb(Number(e.target.value) || 500)}
            className="w-28 px-3 py-1.5 rounded-btn bg-bg border border-border text-sm text-text"
          />
        </div>

        <div className="flex items-center justify-between gap-4">
          <span className="text-sm">{t('settings.oldThreshold')}</span>
          <input
            type="number"
            min={30}
            value={oldFileDays}
            onChange={(e) => setOldFileDays(Number(e.target.value) || 365)}
            className="w-28 px-3 py-1.5 rounded-btn bg-bg border border-border text-sm text-text"
          />
        </div>
      </Card>

      <Card className="space-y-3">
        <h2 className="text-base font-semibold">{t('settings.safetyTitle')}</h2>
        <label className="flex items-start gap-3 cursor-pointer">
          <input
            type="checkbox"
            checked={permanentDeleteSafe}
            onChange={(e) => setPermanentDeleteSafe(e.target.checked)}
            className="mt-1 accent-brand"
          />
          <div>
            <div className="text-sm font-medium">{t('settings.permanentSafeLabel')}</div>
            <div className="text-xs text-muted mt-0.5">{t('settings.permanentSafeDesc')}</div>
          </div>
        </label>
      </Card>

      <Card className="space-y-3">
        <h2 className="text-base font-semibold">{t('settings.exclusions')}</h2>
        <div className="flex gap-2">
          <input
            type="text"
            value={newFolder}
            onChange={(e) => setNewFolder(e.target.value)}
            placeholder="D:\MyImportantFolder"
            className="flex-1 px-3 py-1.5 rounded-btn bg-bg border border-border text-sm text-text"
          />
          <Button
            size="sm"
            onClick={() => {
              addExcludedFolder(newFolder);
              setNewFolder('');
            }}
          >
            <Plus className="w-3.5 h-3.5" />
            {t('settings.addExclusion')}
          </Button>
        </div>

        <div className="space-y-1.5">
          {excludedFolders.map((folder) => (
            <div
              key={folder}
              className="flex items-center justify-between px-3 py-2 rounded-btn bg-surface-2 text-xs"
            >
              <span className="truncate">{folder}</span>
              <button
                type="button"
                onClick={() => removeExcludedFolder(folder)}
                className="text-muted hover:text-notrec"
                aria-label={`Remove ${folder}`}
              >
                <Trash2 className="w-3.5 h-3.5" />
              </button>
            </div>
          ))}
        </div>
      </Card>

      <Card className="flex items-center justify-between gap-4">
        <div>
          <h2 className="text-base font-semibold flex items-center gap-2">
            <Shield className="w-4 h-4 text-review" />
            {t('settings.adminTitle')}
          </h2>
          <p className="text-xs text-muted mt-1">{t('settings.adminDesc')}</p>
        </div>
        {isAdmin ? (
          <span className="inline-flex items-center px-3 py-1 rounded-full text-xs font-medium bg-safe/15 text-safe border border-safe/35 shrink-0">
            {t('settings.adminActive')}
          </span>
        ) : (
          <Button size="sm" onClick={() => void relaunchAsAdmin()}>
            {t('settings.restartAdmin')}
          </Button>
        )}
      </Card>

      <Card className="flex items-start gap-3">
        <Lock className="w-4 h-4 text-brand mt-0.5 shrink-0" />
        <div>
          <h2 className="text-sm font-semibold">
            {t('settings.privacyTitle')} · v{appVersion}
          </h2>
          <p className="text-xs text-muted mt-1">{t('settings.privacyDesc')}</p>
        </div>
      </Card>
    </div>
  );
}
