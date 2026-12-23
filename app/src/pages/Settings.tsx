import { FolderOpen, FolderX, Lock, Moon, Plus, Shield, Sun, Trash2 } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { NumberField } from '@/components/ui/NumberField';
import { pickFolder, relaunchAsAdmin } from '@/lib/api';
import { cn } from '@/lib/utils';
import { useSettingsStore } from '@/stores/settingsStore';

function Row({ label, hint, children }: { label: string; hint?: string; children: ReactNode }) {
  return (
    <div className="flex items-center justify-between gap-6 py-3.5 border-b border-border last:border-b-0">
      <div className="min-w-0">
        <div className="text-sm font-medium">{label}</div>
        {hint ? <div className="text-xs text-muted mt-0.5 leading-relaxed">{hint}</div> : null}
      </div>
      <div className="shrink-0">{children}</div>
    </div>
  );
}

function Segmented<T extends string>({
  value,
  options,
  onChange,
}: {
  value: T;
  options: { value: T; label: ReactNode }[];
  onChange: (v: T) => void;
}) {
  return (
    <div className="inline-flex rounded-[10px] border border-border bg-bg p-0.5">
      {options.map((o) => (
        <button
          key={o.value}
          type="button"
          aria-pressed={value === o.value}
          onClick={() => onChange(o.value)}
          className={cn(
            'inline-flex items-center gap-1.5 h-8 px-3.5 rounded-[8px] text-[13px] transition-colors',
            value === o.value ? 'bg-brand/15 text-brand font-semibold' : 'text-muted hover:text-text'
          )}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}

function Switch({ checked, onChange, label }: { checked: boolean; onChange: (v: boolean) => void; label: string }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
      className={cn(
        'relative w-10 h-[22px] rounded-full transition-colors',
        checked ? 'bg-brand' : 'bg-surface-2 border border-[var(--border-strong)]'
      )}
    >
      <span
        className={cn(
          'absolute top-1/2 -translate-y-1/2 w-4 h-4 rounded-full bg-white shadow transition-[left]',
          checked ? 'left-[21px]' : 'left-[3px]'
        )}
      />
    </button>
  );
}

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
  const [folderError, setFolderError] = useState<string | null>(null);

  const addFolder = () => {
    const value = newFolder.trim();
    if (!value) return;
    // A full Windows path like C:\Something or \\server\share
    if (!/^([a-zA-Z]:\\|\\\\)/.test(value)) {
      setFolderError(t('settings.exclusionInvalid'));
      return;
    }
    setFolderError(null);
    addExcludedFolder(value);
    setNewFolder('');
  };

  const browse = async () => {
    try {
      const folder = await pickFolder();
      if (!folder) return;
      setFolderError(null);
      addExcludedFolder(folder);
    } catch (err) {
      setFolderError(err instanceof Error ? err.message : String(err));
    }
  };

  return (
    <div className="max-w-[760px] space-y-5">
      <Card className="py-1.5">
        <h2 className="eyebrow pt-3">{t('settings.general')}</h2>
        <Row label={t('settings.language')}>
          <Segmented
            value={language}
            onChange={setLanguage}
            options={[
              { value: 'en', label: 'English' },
              { value: 'bn', label: 'বাংলা' },
            ]}
          />
        </Row>
        <Row label={t('settings.theme')}>
          <Segmented
            value={theme}
            onChange={setTheme}
            options={[
              { value: 'dark', label: <><Moon className="w-3.5 h-3.5" />{t('settings.dark')}</> },
              { value: 'light', label: <><Sun className="w-3.5 h-3.5" />{t('settings.light')}</> },
            ]}
          />
        </Row>
      </Card>

      <Card className="py-1.5">
        <h2 className="eyebrow pt-3">{t('settings.thresholds')}</h2>
        <Row label={t('settings.largeThreshold')} hint={t('settings.largeThresholdHint')}>
          <NumberField value={largeFileMinMb} min={10} suffix="MB" onCommit={setLargeFileMinMb} className="w-32" />
        </Row>
        <Row label={t('settings.oldThreshold')} hint={t('settings.oldThresholdHint')}>
          <NumberField
            value={oldFileDays}
            min={30}
            suffix={t('largeOld.daysUnit')}
            onCommit={setOldFileDays}
            className="w-32"
          />
        </Row>
      </Card>

      <Card className="py-1.5">
        <h2 className="eyebrow pt-3">{t('settings.safetyTitle')}</h2>
        <Row label={t('settings.permanentSafeLabel')} hint={t('settings.permanentSafeDesc')}>
          <Switch
            checked={permanentDeleteSafe}
            onChange={setPermanentDeleteSafe}
            label={t('settings.permanentSafeLabel')}
          />
        </Row>
      </Card>

      <Card className="space-y-3">
        <div>
          <h2 className="eyebrow">{t('settings.exclusions')}</h2>
          <p className="text-xs text-muted mt-1.5">{t('settings.exclusionsHint')}</p>
        </div>
        <div className="flex gap-2">
          <input
            type="text"
            value={newFolder}
            onChange={(e) => {
              setNewFolder(e.target.value);
              setFolderError(null);
            }}
            onKeyDown={(e) => {
              if (e.key === 'Enter') addFolder();
            }}
            placeholder="D:\MyImportantFolder"
            className="field flex-1 font-mono text-[13px]"
          />
          <Button onClick={() => void browse()}>
            <FolderOpen className="w-3.5 h-3.5" />
            {t('settings.browse')}
          </Button>
          <Button onClick={addFolder} disabled={!newFolder.trim()}>
            <Plus className="w-3.5 h-3.5" />
            {t('settings.addExclusion')}
          </Button>
        </div>
        {folderError ? <p className="text-xs text-notrec">{folderError}</p> : null}

        {excludedFolders.length === 0 ? (
          <div className="flex items-center gap-2 text-xs text-faint py-1">
            <FolderX className="w-3.5 h-3.5" />
            {t('settings.noExclusions')}
          </div>
        ) : (
          <div className="space-y-1.5">
            {excludedFolders.map((folder) => (
              <div
                key={folder}
                className="flex items-center justify-between gap-3 px-3 py-2 rounded-btn bg-surface-2 text-xs"
              >
                <span className="truncate font-mono">{folder}</span>
                <button
                  type="button"
                  onClick={() => removeExcludedFolder(folder)}
                  className="icon-btn hover:text-notrec"
                  aria-label={t('settings.removeExclusion', { folder })}
                  title={t('settings.removeExclusion', { folder })}
                >
                  <Trash2 className="w-3.5 h-3.5" />
                </button>
              </div>
            ))}
          </div>
        )}
      </Card>

      <Card className="flex items-center justify-between gap-4">
        <div>
          <h2 className="text-sm font-semibold flex items-center gap-2">
            <Shield className="w-4 h-4 text-review" />
            {t('settings.adminTitle')}
          </h2>
          <p className="text-xs text-muted mt-1 leading-relaxed">{t('settings.adminDesc')}</p>
        </div>
        {isAdmin ? (
          <span className="inline-flex items-center px-3 py-1 rounded-full text-xs font-semibold bg-safe/12 text-safe border border-safe/30 shrink-0">
            {t('settings.adminActive')}
          </span>
        ) : (
          <Button size="sm" onClick={() => void relaunchAsAdmin()}>
            {t('settings.restartAdmin')}
          </Button>
        )}
      </Card>

      <div className="flex items-start gap-3 px-1 text-xs text-muted">
        <Lock className="w-4 h-4 text-brand mt-0.5 shrink-0" />
        <div>
          <span className="font-semibold text-text">
            {t('settings.privacyTitle')} · SpaceWise v{appVersion}
          </span>
          <p className="mt-0.5 leading-relaxed">{t('settings.privacyDesc')}</p>
        </div>
      </div>
    </div>
  );
}
