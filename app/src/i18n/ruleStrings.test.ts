import { describe, expect, it } from 'vitest';
import { localizeRuleGroup } from '@/i18n/ruleStrings';
import type { RuleGroup } from '@/types/generated';

const SAMPLE_GROUP: RuleGroup = {
  rule_id: 'proj.node_modules',
  title: 'node_modules (installed JS packages)',
  safety: 'rebuildable',
  category: 'DevArtifacts',
  item_count: 3,
  total_on_disk: 1024,
  why: 'English why',
  impact: 'English impact',
  undo: 'English undo',
  close_apps: [],
  command: 'npm install',
  action: 'delete',
  requires_admin: false,
};

describe('ruleStrings localization', () => {
  it('returns English strings unchanged for en', () => {
    const out = localizeRuleGroup(SAMPLE_GROUP, 'en');
    expect(out.title).toBe(SAMPLE_GROUP.title);
    expect(out.why).toBe('English why');
  });

  it('translates known rule IDs to Bangla while keeping technical names', () => {
    const out = localizeRuleGroup(SAMPLE_GROUP, 'bn');
    expect(out.title).toContain('node_modules');
    expect(out.title).not.toBe(SAMPLE_GROUP.title);
    expect(out.why).toContain('npm');
  });
});
