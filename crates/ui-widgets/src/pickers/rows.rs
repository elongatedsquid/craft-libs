//! `EntryRows`: the entries of a picker as the rows of its option list.

use super::dress::{RowDress, SelectPicture};
use crate::contract::{Entry, Props as _, TooltipSpec};
use crate::list::{ChosenOption, HueTarget, ListRow, ThumbAspect, ThumbSize};
use crate::primitives::IconSpec;
use crate::runtime::env::Label;
use crate::style::Hue;
use craft_behavior::{DisplayOrder, ItemSource};
use std::borrow::Cow;

/// How an open pick list (a select's, a combo box's, a number field's presets) heads a group of its options. An app sets
/// it once at its root (`RootEnv::values`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, crate::runtime::env::EnvValue, crate::contract::MemoProps)]
#[non_exhaustive]
pub enum PickListHeading {
    /// A list heading row (`ListRow::heading`).
    #[default]
    Heading,
    /// A muted caption (`ListRow::caption_head`), as a menu heads its groups, so a heading does not read like an
    /// option. FilmCraft's.
    Caption,
}

impl PickListHeading {
    /// The row that heads a group labelled `label`.
    pub(crate) fn row<'r>(self, label: Label) -> ListRow<'r> {
        match self {
            PickListHeading::Heading => ListRow::new(label).heading(),
            PickListHeading::Caption => ListRow::new(label).caption_head(),
        }
    }
}

/// How wide an open pick list (a select's, a combo box's) is beside its field. An app sets it once at its root
/// (`RootEnv::values`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, crate::runtime::env::EnvValue, crate::contract::MemoProps)]
#[non_exhaustive]
pub enum PickListWidth {
    /// At least as wide as its field.
    #[default]
    Field,
    /// As wide as its rows, from the field's start edge: a list of short options under a wide field stays narrow.
    /// LoopCraft's.
    Content,
}

impl PickListWidth {
    /// The overlay of a pick list, at this width.
    pub(crate) fn apply(self, overlay: crate::contract::Overlay) -> crate::contract::Overlay {
        match self {
            PickListWidth::Field => overlay,
            PickListWidth::Content => overlay.min_width(craft_behavior::overlay::MinWidth::None),
        }
    }
}

/// Each entry's shortcut as shown and as spoken, each passed through `resolve` (the scope's language), for
/// [`EntryRows::new`].
pub(super) fn shortcuts<T>(entries: &[Entry<T>], resolve: impl Fn(&Label) -> Label) -> Vec<Option<(Label, Label)>> {
    entries.iter().map(|entry| Some((resolve(entry.shortcut_text()?), resolve(entry.spoken_shortcut_text()?)))).collect()
}

/// The entries as a collection source, keyed by entry position: the entries are fixed while the list is open, and the
/// list's filter leaves out the ones that do not match.
pub(super) struct EntryRows<'e, 'l, T> {
    entries: &'e [Entry<T>],
    labels: &'l [Label],
    /// Each entry's shortcut as shown and as spoken, resolved like the labels.
    shortcuts: &'l [Option<(Label, Label)>],
    /// The options keep a mark column with a check on the chosen one: not under [`ChosenOption::Accent`], whose fill
    /// alone marks it.
    marked: bool,
    /// How a group's heading reads.
    heading: PickListHeading,
}

/// Non-generic row metadata extracted from an [`Entry<T>`] so [`build_entry_row`] compiles once.
struct EntryRowMeta<'a> {
    label: &'a Label,
    enabled: bool,
    checked: Option<bool>,
    key_text: Option<&'a str>,
    hue: Option<Hue>,
    icon: Option<&'a IconSpec<'static>>,
    shortcut: Option<&'a (Label, Label)>,
    why_disabled: Option<&'a Label>,
    description: Option<&'a Label>,
}

/// Non-generic builder for the common parts of a picker entry row, shared across all `EntryRows<T>`.
#[inline(never)]
fn build_entry_row<'r>(meta: EntryRowMeta<'_>) -> ListRow<'r> {
    let row = ListRow::new(meta.label.clone()).option().enabled(meta.enabled);
    let row = match meta.checked {
        Some(checked) => row.check(checked),
        None => row,
    };
    // The collection's member node puts the picker's key before the entry key.
    let row = match meta.key_text {
        Some(key) => row.automation_key(key),
        None => row,
    };
    let row = match meta.hue {
        Some(hue) => row.hue(hue, HueTarget::Label),
        None => row,
    };
    let row = match meta.icon {
        Some(icon) => row.icon(icon.clone()),
        None => row,
    };
    // The shortcut reads after the label in the name: the trailing text alone has no node.
    let row = match meta.shortcut {
        Some((shown, spoken)) => row.trailing(shown.clone()).accessible_name(format!("{}, {}", meta.label.as_str(), spoken.as_str())),
        None => row,
    };
    match (meta.why_disabled, meta.description) {
        (Some(reason), _) => row.description(reason.as_str()).tooltip(TooltipSpec::new(reason.clone()).disabled_text(reason.clone())),
        (None, Some(text)) if meta.enabled => row.description(text.as_str()).tooltip(TooltipSpec::new(text.clone())),
        _ => row,
    }
}

/// Per-entry item/enabled flags for [`ErasedEntryRows`].
#[derive(Clone, Copy)]
pub(super) struct EntryFlags {
    pub(super) is_item: bool,
    pub(super) enabled: bool,
}

/// Non-generic [`ItemSource<usize>`] over picker entries so `List::show_items` compiles once for all `Select<T>`.
pub(super) struct ErasedEntryRows<'a> {
    flags: &'a [EntryFlags],
    labels: &'a [Label],
}

impl<'a> ErasedEntryRows<'a> {
    pub(super) fn new(flags: &'a [EntryFlags], labels: &'a [Label]) -> Self {
        ErasedEntryRows { flags, labels }
    }

    pub(super) fn is_enabled_item(&self, at: usize) -> bool {
        self.flags.get(at).is_some_and(|f| f.is_item && f.enabled)
    }
}

impl DisplayOrder<usize> for ErasedEntryRows<'_> {
    fn len(&self) -> usize {
        self.flags.len()
    }

    fn key(&self, at: usize) -> usize {
        at
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        (*key < self.flags.len()).then_some(*key)
    }

    fn is_section(&self, at: usize) -> bool {
        !self.flags[at].is_item
    }

    fn enabled(&self, at: usize) -> bool {
        self.flags[at].enabled
    }

    fn text(&self, at: usize) -> Option<Cow<'_, str>> {
        self.flags[at].is_item.then(|| Cow::Borrowed(self.labels[at].as_str()))
    }
}

impl ItemSource<usize> for ErasedEntryRows<'_> {}

impl<'e, 'l, T> EntryRows<'e, 'l, T> {
    pub(super) fn new(
        entries: &'e [Entry<T>],
        labels: &'l [Label],
        shortcuts: &'l [Option<(Label, Label)>],
        chosen: ChosenOption,
        heading: PickListHeading,
    ) -> Self {
        EntryRows { entries, labels, shortcuts, marked: chosen != ChosenOption::Accent, heading }
    }

    /// The row of the entry at `at`: its label, in the entry's hue when it has one, and icon as an option, checked
    /// when it is the `chosen` entry, its shortcut text at the trailing end, the app's [`PickListHeading`] row for a
    /// heading, a separator row for a separator, the host's picture as the thumbnail at its aspect and its dress over
    /// the rest.
    pub(super) fn row<'r>(
        &self,
        at: usize,
        chosen: Option<usize>,
        dress: Option<&RowDress<'r, T>>,
        picture: Option<(&SelectPicture<'r, T>, ThumbAspect)>,
    ) -> ListRow<'r>
    where
        'e: 'r,
    {
        let entries: &'e [Entry<T>] = self.entries;
        let entry = &entries[at];
        let Some(value) = entry.value() else {
            return if entry.is_heading() { self.heading.row(self.labels[at].clone()) } else { ListRow::separator() };
        };
        let row = build_entry_row(EntryRowMeta {
            label: &self.labels[at],
            enabled: entry.is_enabled(),
            checked: self.marked.then_some(chosen == Some(at)),
            key_text: entry.key_text(),
            hue: entry.hue_of(),
            icon: entry.icon_spec(),
            shortcut: self.shortcuts.get(at).and_then(Option::as_ref),
            why_disabled: entry.why_disabled(),
            description: entry.description_text(),
        });
        let row = match picture {
            Some((picture, aspect)) => {
                let picture = picture.clone();
                row.thumb_aspect(ThumbSize::Small, aspect, move |cx, rect| picture.paint(value, cx, rect))
            }
            None => row,
        };
        match dress {
            Some(dress) => dress.apply(value, row),
            None => row,
        }
    }
}

impl<T> DisplayOrder<usize> for EntryRows<'_, '_, T> {
    fn len(&self) -> usize {
        self.entries.len()
    }

    fn key(&self, at: usize) -> usize {
        at
    }

    fn index_of(&self, key: &usize) -> Option<usize> {
        (*key < self.entries.len()).then_some(*key)
    }

    fn is_section(&self, at: usize) -> bool {
        !self.entries[at].is_item()
    }

    fn enabled(&self, at: usize) -> bool {
        self.entries[at].is_enabled()
    }

    fn text(&self, at: usize) -> Option<Cow<'_, str>> {
        self.entries[at].is_item().then(|| Cow::Borrowed(self.labels[at].as_str()))
    }
}

impl<T> ItemSource<usize> for EntryRows<'_, '_, T> {}
