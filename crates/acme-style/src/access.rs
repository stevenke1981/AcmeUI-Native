//! Accessibility state a node reports to assistive technology.
//!
//! ROADMAP 126 (owner decision, 2026-12-15): components report checked,
//! selected, current and value as state, instead of drawing a glyph into
//! the node's name ("● Option", "▶ Pay"). The accessibility bridge reads
//! this state from the node's [`crate::Style`].

/// A role a node reports in place of the one its widget implies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccessRole {
    /// One option of a radio group; [`AccessState::checked`] says whether
    /// it is the chosen one.
    RadioButton,
    /// A set of radio buttons, of which one is checked.
    RadioGroup,
    /// A check box; [`AccessState::checked`] says whether it is checked
    /// (ROADMAP 139).
    CheckBox,
}

/// Which kind of "current" item a node is within its set (ARIA
/// `aria-current`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccessCurrent {
    /// The current page in a set of pages.
    Page,
    /// The current step in a process.
    Step,
    /// The current location, such as in a breadcrumb.
    Location,
    /// The current date in a calendar.
    Date,
    /// The current item of another kind of set.
    True,
}

/// State reported to assistive technology. Every field is optional, and an
/// empty state reports nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AccessState {
    /// A role that replaces the widget's own.
    pub role: Option<AccessRole>,
    /// A name for a node that has none, such as a group.
    pub name: Option<String>,
    /// Checked (checkbox, radio button) or pressed (toggle button) state.
    pub checked: Option<bool>,
    /// Selected state within a selectable set.
    pub selected: Option<bool>,
    /// The node is the current item of its set.
    pub current: Option<AccessCurrent>,
    /// A value read after the name, such as "3 of 5".
    pub value: Option<String>,
    /// Expanded or collapsed state of a disclosure, such as an accordion
    /// section title (ROADMAP 127).
    pub expanded: Option<bool>,
}

impl AccessState {
    /// Whether the state reports nothing.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Merge `other` into `self`: each field `other` sets overwrites.
    pub fn merge(&mut self, other: &Self) {
        if other.role.is_some() {
            self.role = other.role;
        }
        if other.name.is_some() {
            self.name.clone_from(&other.name);
        }
        if other.checked.is_some() {
            self.checked = other.checked;
        }
        if other.selected.is_some() {
            self.selected = other.selected;
        }
        if other.current.is_some() {
            self.current = other.current;
        }
        if other.value.is_some() {
            self.value.clone_from(&other.value);
        }
        if other.expanded.is_some() {
            self.expanded = other.expanded;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_default_state_is_empty_and_merge_overwrites_set_fields() {
        let mut state = AccessState::default();
        assert!(state.is_empty());
        state.merge(&AccessState {
            checked: Some(true),
            value: Some("3 of 5".into()),
            ..AccessState::default()
        });
        state.merge(&AccessState {
            checked: Some(false),
            ..AccessState::default()
        });
        assert_eq!(state.checked, Some(false));
        assert_eq!(state.value.as_deref(), Some("3 of 5"));
        assert!(!state.is_empty());
    }
}
