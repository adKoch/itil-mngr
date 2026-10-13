//! How groups are printed: a list of them and the detail of one with its members.

use kernel::{Group, People, User};
use serde_json::{Value, json};

use crate::commands::users::user_line;
use crate::report::Report;

pub struct GroupList {
    groups: Vec<Group>,
}

impl GroupList {
    pub fn new(groups: &[Group]) -> Self {
        Self {
            groups: groups.to_vec(),
        }
    }
}

impl Report for GroupList {
    fn human(&self) -> String {
        if self.groups.is_empty() {
            return "no groups".to_owned();
        }
        let lines: Vec<String> = self.groups.iter().map(group_line).collect();
        lines.join("\n")
    }

    fn json(&self) -> Value {
        json!({ "groups": self.groups })
    }
}

pub struct GroupDetail {
    group: Group,
    members: Vec<User>,
}

impl GroupDetail {
    /// `None` when there is no such group.
    pub fn of(people: &People, key: &str) -> Option<Self> {
        let group = people.group(key)?.clone();
        let members = group
            .members
            .iter()
            .filter_map(|member| people.user(member).cloned())
            .collect();
        Some(Self { group, members })
    }
}

impl Report for GroupDetail {
    fn human(&self) -> String {
        let mut lines = vec![group_line(&self.group)];
        lines.extend(
            self.members
                .iter()
                .map(|member| format!("  {}", user_line(member))),
        );
        lines.join("\n")
    }

    /// The group as stored.
    fn json(&self) -> Value {
        json!(self.group)
    }
}

/// `dba (Database admins), 2 members`; the key alone stands for a group without a display name.
fn group_line(group: &Group) -> String {
    let key = match &group.name {
        Some(name) => format!("{} ({name})", group.key),
        None => group.key.clone(),
    };
    let count = group.members.len();
    let noun = if count == 1 { "member" } else { "members" };
    format!("{key}, {count} {noun}")
}
