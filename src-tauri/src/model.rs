use crate::{params::Params, say};
use serde::{Deserialize, Serialize};

fn yes() -> bool {
    true
}

fn is_yes(value: &bool) -> bool {
    *value
}

/// The same fields as in GulaMacro, so that both apps read each other's files.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Macro {
    pub id: String,
    pub name: String,
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub enabled: bool,
    pub triggers: Vec<Step>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<Step>,
    pub actions: Vec<Action>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<String>,
}

/// A trigger or a condition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Params::is_empty")]
    pub params: Params,
}

/// An [`IF`] action runs `then` when `condition` holds and `otherwise` when it does not.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Action {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Params::is_empty")]
    pub params: Params,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Step>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub then: Vec<Action>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub otherwise: Vec<Action>,
}

pub const IF: &str = "if";
pub const COMMAND: &str = "run_command";

fn params(pairs: &[(&str, &str)]) -> Params {
    pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

impl Macro {
    pub fn new(id: &str, name: &str, triggers: Vec<Step>, constraints: Vec<Step>, actions: Vec<Action>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            enabled: true,
            triggers,
            constraints,
            actions,
            category: None,
            tags: Vec::new(),
            workspace: None,
        }
    }
}

impl Step {
    pub fn new(kind: &str, pairs: &[(&str, &str)]) -> Self {
        Self { kind: kind.into(), params: params(pairs) }
    }
}

impl Action {
    pub fn new(kind: &str, pairs: &[(&str, &str)]) -> Self {
        Self { kind: kind.into(), params: params(pairs), condition: None, then: Vec::new(), otherwise: Vec::new() }
    }

    #[cfg(test)]
    pub fn when(condition: Step, then: Vec<Action>, otherwise: Vec<Action>) -> Self {
        Self { condition: Some(condition), then, otherwise, ..Self::new(IF, &[]) }
    }
}

/// They move files and windows, so the user turns them on.
pub fn examples() -> Vec<Macro> {
    let off = |example: Macro| Macro { enabled: false, ..example };
    vec![
        off(Macro::new(
            "rapikan-unduhan",
            &say!("Rapikan unduhan", "Tidy downloads"),
            vec![Step::new("file_added", &[("folder", "{downloads}"), ("pattern", "*.pdf")])],
            vec![],
            vec![Action::new("move_file", &[("file", "{trigger.path}"), ("to", "{documents}")])],
        )),
        off(Macro::new(
            "mode-kerja",
            &say!("Mode kerja", "Work mode"),
            vec![Step::new("hotkey", &[("keys", "Ctrl+Alt+K")])],
            vec![Step::new("day_of_week", &[("days", "MON,TUE,WED,THU,FRI")])],
            vec![
                Action::new("open", &[("target", "vscode://")]),
                Action::new("open", &[("target", "https://github.com")]),
                Action::new("arrange_windows", &[("left", "Code.exe"), ("right", "{browser}"), ("percent", "60")]),
            ],
        )),
        off(Macro::new(
            "hemat-baterai",
            &say!("Hemat baterai", "Save battery"),
            vec![Step::new("battery_level", &[("op", "below"), ("percent", "20")])],
            vec![],
            vec![Action::new(
                "notify",
                &[
                    ("title", &say!("Baterai hampir habis", "Battery almost empty")),
                    (
                        "text",
                        &say!("Tinggal di bawah 20%, colok pengisi daya.", "Less than 20% left, plug in the charger."),
                    ),
                ],
            )],
        )),
    ]
}

#[cfg(test)]
mod tests;
