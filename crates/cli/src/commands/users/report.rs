//! How users are printed: a list of them and the detail of one with their groups.

use kernel::{People, User};
use serde_json::{Value, json};

use crate::report::Report;

pub struct UserList {
    users: Vec<User>,
}

impl UserList {
    pub fn new(users: &[User]) -> Self {
        Self {
            users: users.to_vec(),
        }
    }
}

impl Report for UserList {
    fn human(&self) -> String {
        if self.users.is_empty() {
            return "no users".to_owned();
        }
        let lines: Vec<String> = self.users.iter().map(user_line).collect();
        lines.join("\n")
    }

    fn json(&self) -> Value {
        json!({ "users": self.users })
    }
}

pub struct UserDetail {
    user: User,
    groups: Vec<String>,
}

impl UserDetail {
    /// `None` when there is no such user.
    pub fn of(people: &People, key: &str) -> Option<Self> {
        let user = people.user(key)?.clone();
        Some(Self {
            groups: people.groups_of(key),
            user,
        })
    }
}

impl Report for UserDetail {
    fn human(&self) -> String {
        let groups = if self.groups.is_empty() {
            "none".to_owned()
        } else {
            self.groups.join(", ")
        };
        format!("{}\ngroups: {groups}", user_line(&self.user))
    }

    /// The user as stored, with the keys of their groups.
    fn json(&self) -> Value {
        json!({ "key": self.user.key, "name": self.user.name, "groups": self.groups })
    }
}

/// `adam (Adam K)`, or the key alone when the user has no display name; `group show` uses it for members.
pub(crate) fn user_line(user: &User) -> String {
    match &user.name {
        Some(name) => format!("{} ({name})", user.key),
        None => user.key.clone(),
    }
}
