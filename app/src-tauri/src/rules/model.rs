use serde::Deserialize;

use crate::models::{Category, Safety};

#[derive(Debug, Clone, Deserialize)]
pub struct RulesFile {
    pub schema_version: u32,
    #[serde(default)]
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rule {
    pub id: String,
    pub title: String,
    pub category: RuleCategory,
    pub safety: RuleSafety,
    #[serde(rename = "match")]
    pub match_spec: RuleMatch,
    #[serde(default = "default_target")]
    pub target: RuleTarget,
    pub why: String,
    pub impact: String,
    pub undo: String,
    #[serde(default)]
    pub close_apps: Vec<String>,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default = "default_action")]
    pub action: RuleAction,
    #[serde(default)]
    pub requires_admin: bool,
    #[serde(default)]
    pub overrides_ancestor: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleSafety {
    Safe,
    Rebuildable,
    Review,
    NotRecommended,
    Locked,
}

impl RuleSafety {
    pub fn to_safety(self) -> Option<Safety> {
        match self {
            RuleSafety::Safe => Some(Safety::Safe),
            RuleSafety::Rebuildable => Some(Safety::Rebuildable),
            RuleSafety::Review => Some(Safety::Review),
            RuleSafety::NotRecommended => Some(Safety::NotRecommended),
            RuleSafety::Locked => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleCategory {
    SystemJunk,
    BrowserCache,
    AppCache,
    AiTools,
    DevCache,
    DevArtifacts,
    Screenshots,
    Downloads,
    Videos,
    Photos,
    Audio,
    Documents,
    Archives,
    Installers,
    DiskImages,
    VirtualDisks,
    Other,
}

impl From<RuleCategory> for Category {
    fn from(value: RuleCategory) -> Self {
        match value {
            RuleCategory::SystemJunk => Category::SystemJunk,
            RuleCategory::BrowserCache => Category::BrowserCache,
            RuleCategory::AppCache => Category::AppCache,
            RuleCategory::AiTools => Category::AiTools,
            RuleCategory::DevCache => Category::DevCache,
            RuleCategory::DevArtifacts => Category::DevArtifacts,
            RuleCategory::Screenshots => Category::Screenshots,
            RuleCategory::Downloads => Category::Downloads,
            RuleCategory::Videos => Category::Videos,
            RuleCategory::Photos => Category::Photos,
            RuleCategory::Audio => Category::Audio,
            RuleCategory::Documents => Category::Documents,
            RuleCategory::Archives => Category::Archives,
            RuleCategory::Installers => Category::Installers,
            RuleCategory::DiskImages => Category::DiskImages,
            RuleCategory::VirtualDisks => Category::VirtualDisks,
            RuleCategory::Other => Category::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleTarget {
    #[serde(rename = "self")]
    SelfTarget,
    Contents,
}

fn default_target() -> RuleTarget {
    RuleTarget::SelfTarget
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuleAction {
    Delete,
    CommandOnly,
    OpenTool,
    None,
}

impl RuleAction {
    pub fn as_str(self) -> &'static str {
        match self {
            RuleAction::Delete => "delete",
            RuleAction::CommandOnly => "command_only",
            RuleAction::OpenTool => "open_tool",
            RuleAction::None => "none",
        }
    }
}

fn default_action() -> RuleAction {
    RuleAction::Delete
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RuleMatch {
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub dir_names: Vec<String>,
    #[serde(default)]
    pub requires_marker: Vec<String>,
    #[serde(default)]
    pub requires_inside: Vec<String>,
    #[serde(default)]
    pub file_globs: Vec<String>,
    #[serde(default)]
    pub extensions: Vec<String>,
    #[serde(default)]
    pub requires_gitignored: bool,
    #[serde(default)]
    pub min_age_days: u64,
    #[serde(default)]
    pub special: Option<String>,
}
