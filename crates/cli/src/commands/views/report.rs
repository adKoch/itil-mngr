//! How views are printed: the list, one view with its query, and the one just removed.

use kernel::View;
use serde_json::{Value, json};

use crate::report::Report;

pub struct ViewList {
    views: Vec<View>,
}

impl ViewList {
    pub fn new(views: &[View]) -> Self {
        Self {
            views: views.to_vec(),
        }
    }
}

impl Report for ViewList {
    fn human(&self) -> String {
        if self.views.is_empty() {
            return "no views".to_owned();
        }
        let lines: Vec<String> = self.views.iter().map(view_line).collect();
        lines.join("\n")
    }

    /// Each view as it is stored.
    fn json(&self) -> Value {
        json!({ "views": self.views })
    }
}

/// A view as `show` prints it, or as `add` does after the word "added".
pub struct ViewShown {
    view: View,
    heading: &'static str,
}

impl ViewShown {
    pub fn shown(view: View) -> Self {
        let heading = "view";
        Self { view, heading }
    }

    pub fn added(view: View) -> Self {
        let heading = "added view";
        Self { view, heading }
    }
}

impl Report for ViewShown {
    fn human(&self) -> String {
        let mut lines = vec![format!("{} {}", self.heading, view_line(&self.view))];
        if !self.view.description.is_empty() {
            lines.push(self.view.description.clone());
        }
        lines.push(format!("query: {}", json!(self.view.query)));
        lines.join("\n")
    }

    /// The view as it is stored.
    fn json(&self) -> Value {
        json!(self.view)
    }
}

pub struct ViewRemoved {
    removed: View,
}

impl ViewRemoved {
    pub fn new(removed: View) -> Self {
        Self { removed }
    }
}

impl Report for ViewRemoved {
    fn human(&self) -> String {
        format!("removed view {}", view_line(&self.removed))
    }

    fn json(&self) -> Value {
        json!({ "removed": self.removed })
    }
}

fn view_line(view: &View) -> String {
    format!("{}  {}", view.key, view.name)
}
