//! Users and groups: data the tool manages (REQ-002 §2.1). The kernel decides which additions are accepted;
//! storage keeps them, and the assignment check takes their keys as the known names (ADR-006).

mod error;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

pub use error::PeopleError;

/// Someone records can be assigned to; `key` is what a record's assignee holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct User {
    pub key: String,
    /// A display name, for example "Adam K".
    #[serde(default)]
    pub name: Option<String>,
}

impl User {
    pub fn new(key: &str, name: Option<&str>) -> Self {
        User {
            key: key.to_owned(),
            name: name.map(str::to_owned),
        }
    }
}

/// A team records can be assigned to; it holds its members' user keys in the order added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub key: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub members: Vec<String>,
}

impl Group {
    pub fn new(key: &str, name: Option<&str>) -> Self {
        Group {
            key: key.to_owned(),
            name: name.map(str::to_owned),
            members: Vec::new(),
        }
    }
}

/// The payload of a `group_member_added` schema event.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemberAdded {
    pub group: String,
    pub user: String,
}

/// Every user and group, in the order added.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct People {
    users: Vec<User>,
    groups: Vec<Group>,
}

impl People {
    /// Rebuilds the people from stored rows, checking each as if it were added now (ADR-011).
    pub fn from_stored(users: Vec<User>, groups: Vec<Group>) -> Result<Self, PeopleError> {
        let mut people = People::default();
        for user in users {
            people.add_user(user)?;
        }
        for group in groups {
            people.add_group(group)?;
        }
        Ok(people)
    }

    pub fn users(&self) -> &[User] {
        &self.users
    }

    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    pub fn user(&self, key: &str) -> Option<&User> {
        self.users.iter().find(|user| user.key == key)
    }

    pub fn group(&self, key: &str) -> Option<&Group> {
        self.groups.iter().find(|group| group.key == key)
    }

    /// The keys of the groups the user is a member of, in the order the groups were added.
    pub fn groups_of(&self, user: &str) -> Vec<String> {
        self.groups
            .iter()
            .filter(|group| group.members.iter().any(|member| member == user))
            .map(|group| group.key.clone())
            .collect()
    }

    pub fn add_user(&mut self, user: User) -> Result<(), PeopleError> {
        check_key(&user.key, "user")?;
        if self.user(&user.key).is_some() {
            return Err(PeopleError::UserExists { key: user.key });
        }
        self.users.push(user);
        Ok(())
    }

    /// Adds a group; the members it already lists must be known users, each listed once.
    pub fn add_group(&mut self, group: Group) -> Result<(), PeopleError> {
        check_key(&group.key, "group")?;
        if self.group(&group.key).is_some() {
            return Err(PeopleError::GroupExists { key: group.key });
        }
        let mut added = Group {
            members: Vec::new(),
            ..group.clone()
        };
        for member in group.members {
            self.check_new_member(&added, &member)?;
            added.members.push(member);
        }
        self.groups.push(added);
        Ok(())
    }

    /// Adds a known user to a known group and returns the event to log.
    pub fn add_member(&mut self, group: &str, user: &str) -> Result<MemberAdded, PeopleError> {
        let index = self.index_of_group(group)?;
        self.check_new_member(&self.groups[index], user)?;
        self.groups[index].members.push(user.to_owned());
        Ok(MemberAdded {
            group: group.to_owned(),
            user: user.to_owned(),
        })
    }

    fn index_of_group(&self, key: &str) -> Result<usize, PeopleError> {
        let index = self.groups.iter().position(|group| group.key == key);
        index.ok_or_else(|| PeopleError::UnknownGroup {
            key: key.to_owned(),
        })
    }

    fn check_new_member(&self, group: &Group, user: &str) -> Result<(), PeopleError> {
        if self.user(user).is_none() {
            return Err(PeopleError::UnknownUser {
                key: user.to_owned(),
            });
        }
        if group.members.iter().any(|member| member == user) {
            return Err(PeopleError::AlreadyMember {
                group: group.key.clone(),
                user: user.to_owned(),
            });
        }
        Ok(())
    }
}

fn check_key(key: &str, kind: &'static str) -> Result<(), PeopleError> {
    if key.trim().is_empty() {
        return Err(PeopleError::BlankKey { kind });
    }
    Ok(())
}
