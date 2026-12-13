//! One row of a list, and how a query ranks the rows.
//!
//! The launcher lists apps, windows and agent sessions as [`Item`]s, the
//! side canvas lists sessions the same way, and so does the settings search;
//! [`rank`] orders them against what was typed.

use crate::matching::score;

/// One row: something that can be picked.
#[derive(Clone, Debug)]
pub struct Item {
    /// The line someone reads and types against.
    pub title: String,
    /// The dimmer second line — a comment, a window's app, a path.
    pub subtitle: Option<String>,
    /// Icon theme name, resolved by the view.
    pub icon: Option<String>,
    /// What the thing behind the row is doing, drawn as a small dot in the
    /// icon's place — an agent session at work, idle, or waiting on someone.
    pub activity: Option<Activity>,
    /// A box in the icon's place, ticked or not: an option of a question
    /// that takes several answers.
    pub checked: Option<bool>,
    /// Extra text that matches but is never shown: keywords, the binary name,
    /// the app id behind a window.
    pub search_terms: Vec<String>,
    /// A word in a pill at the row's end, in place of the source's badge:
    /// the chat app an agent session was written to from, away from the
    /// desktop.
    pub pill: Option<String>,
    /// A section header over the rows after it, rather than something to
    /// pick: drawn as a small label, and passed over by the highlight.
    pub heading: bool,
    /// Which source this came from, and its index there. The launcher hands
    /// this back to activate the item.
    pub origin: Origin,
}

impl Item {
    /// A section header titled `title`, from `source`. Its origin's index is
    /// [`Origin::HEADING`], which names nothing in the source.
    pub fn heading(title: impl Into<String>, source: usize) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            icon: None,
            activity: None,
            checked: None,
            search_terms: Vec::new(),
            pill: None,
            heading: true,
            origin: Origin {
                source,
                index: Origin::HEADING,
            },
        }
    }
}

/// What a row's item is doing. The view picks the colour from the theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    /// Busy: the accent.
    Working,
    /// Nothing happening, or stopped: a faint gray.
    Idle,
    /// Blocked until someone answers: yellow.
    Waiting,
    /// Not running at all, only kept to be taken up again: a faint gray ring.
    Dormant,
    /// Finished, and nobody has looked yet: green.
    Done,
}

/// Where an item came from, so the right source is asked to act on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Origin {
    pub source: usize,
    pub index: usize,
}

impl Origin {
    /// The index a section header carries: past the end of any source, so
    /// looking it up finds nothing.
    pub const HEADING: usize = usize::MAX;
}

// ---------------------------------------------------------------------------
// Moving through rows
// ---------------------------------------------------------------------------

/// The row `delta` rows from `from`, wrapping round the ends, and on past any
/// section headers in the direction it moved. `None` when no row can be
/// picked.
///
/// Wrapping, because a list that stops at the end makes someone check where
/// the end was.
pub fn step(items: &[Item], from: usize, delta: isize) -> Option<usize> {
    let count = items.len() as isize;
    if count == 0 {
        return None;
    }
    let mut at = (from as isize + delta).rem_euclid(count);
    let towards = if delta < 0 { -1 } else { 1 };
    for _ in 0..count {
        if !items[at as usize].heading {
            return Some(at as usize);
        }
        at = (at + towards).rem_euclid(count);
    }
    None
}

/// The row to pick at or near `index`: itself, else the first that can be
/// picked after it, else the last before it. `None` when none can be.
///
/// For a list that changed under its highlight: the first row of a fresh
/// list is index 0, which may be a header.
pub fn nearest(items: &[Item], index: usize) -> Option<usize> {
    let index = index.min(items.len().checked_sub(1)?);
    (index..items.len())
        .find(|&at| !items[at].heading)
        .or_else(|| (0..index).rev().find(|&at| !items[at].heading))
}

// ---------------------------------------------------------------------------
// Matching
// ---------------------------------------------------------------------------

/// A matched item, with the score that ordered it.
#[derive(Clone, Copy, Debug)]
pub struct Match {
    pub index: usize,
    pub score: i32,
}

/// Rank `items` against `query`, best first.
///
/// An empty query keeps everything in the order the sources gave it, which is
/// the order someone browsing with the arrow keys expects.
pub fn rank(items: &[Item], query: &str) -> Vec<Match> {
    if query.trim().is_empty() {
        return items
            .iter()
            .enumerate()
            .map(|(index, _)| Match { index, score: 0 })
            .collect();
    }

    let query = query.trim();
    let mut matches: Vec<Match> = items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            // The title is what someone is aiming at; everything else is a way
            // of still finding the item when they aimed at something adjacent,
            // so it scores lower and can never outrank a title hit.
            let title = score(&item.title, query);
            let secondary = item
                .subtitle
                .iter()
                .map(String::as_str)
                .chain(item.search_terms.iter().map(String::as_str))
                .filter_map(|text| score(text, query))
                .max()
                .map(|score| score / 2 - 20);

            let best = match (title, secondary) {
                (Some(a), Some(b)) => a.max(b),
                (Some(a), None) => a,
                (None, Some(b)) => b,
                (None, None) => return None,
            };
            Some(Match { index, score: best })
        })
        .collect();

    // Ties keep source order — a stable sort, so an unscored browse and a
    // fully tied query look the same.
    matches.sort_by_key(|m| std::cmp::Reverse(m.score));
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(title: &str) -> Item {
        Item {
            title: title.to_string(),
            subtitle: None,
            icon: None,
            activity: None,
            checked: None,
            search_terms: Vec::new(),
            pill: None,
            heading: false,
            origin: Origin {
                source: 0,
                index: 0,
            },
        }
    }

    fn headed(titles: &[&str]) -> Vec<Item> {
        titles
            .iter()
            .map(|title| match title.strip_prefix('#') {
                Some(heading) => Item::heading(heading, 0),
                None => item(title),
            })
            .collect()
    }

    #[test]
    fn stepping_passes_over_headings_and_wraps() {
        let items = headed(&["#Working", "a", "b", "#Idle", "c"]);
        assert_eq!(step(&items, 1, 1), Some(2));
        assert_eq!(step(&items, 2, 1), Some(4), "over the Idle heading");
        assert_eq!(
            step(&items, 4, 1),
            Some(1),
            "round the end and over Working"
        );
        assert_eq!(step(&items, 1, -1), Some(4), "round the start");
        assert_eq!(step(&items, 4, -1), Some(2));
        assert_eq!(step(&headed(&["#Only"]), 0, 1), None);
        assert_eq!(step(&[], 0, 1), None);
    }

    #[test]
    fn the_nearest_row_to_pick_is_never_a_heading() {
        let items = headed(&["#Working", "a", "#Idle", "b"]);
        assert_eq!(nearest(&items, 0), Some(1));
        assert_eq!(nearest(&items, 2), Some(3));
        assert_eq!(nearest(&items, 9), Some(3), "past the end: the last row");
        let trailing = headed(&["a", "#Idle"]);
        assert_eq!(nearest(&trailing, 1), Some(0), "back when nothing follows");
        assert_eq!(nearest(&[], 0), None);
    }

    #[test]
    fn the_shorter_of_two_matching_names_wins() {
        let items = [item("Files"), item("Files Preferences Dialog")];
        let ranked = rank(&items, "files");
        assert_eq!(ranked[0].index, 0);
    }

    #[test]
    fn an_empty_query_keeps_every_item_in_order() {
        let items = [item("b"), item("a")];
        let ranked = rank(&items, "  ");
        assert_eq!(ranked.len(), 2);
        assert_eq!(ranked[0].index, 0);
    }

    #[test]
    fn a_title_hit_outranks_a_keyword_hit() {
        let mut keyworded = item("Zed");
        keyworded.search_terms = vec!["terminal".to_string()];
        let items = [item("Terminal"), keyworded];
        let ranked = rank(&items, "terminal");
        assert_eq!(ranked[0].index, 0);
    }
}
