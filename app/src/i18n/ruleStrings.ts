import rulesBnRaw from '@/i18n/rules.bn.json';
import type { Language } from '@/stores/settingsStore';
import type { RuleGroup } from '@/types/generated';

interface RuleTranslation {
  title: string;
  why: string;
  impact: string;
  undo: string;
}

const RULES_BN: Record<string, RuleTranslation> = rulesBnRaw;

export function localizeRuleGroup(group: RuleGroup, lang: Language): RuleGroup {
  if (lang !== 'bn') {
    return group;
  }
  const bn = RULES_BN[group.rule_id];
  if (!bn) {
    return group;
  }
  return {
    ...group,
    title: bn.title,
    why: bn.why,
    impact: bn.impact,
    undo: bn.undo,
  };
}
